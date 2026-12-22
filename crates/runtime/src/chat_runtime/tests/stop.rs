//! Stopping one helper (helper-stop S8): one desktop client per chat, and a
//! fresh one when the chat is (re)opened. This is the client the chat's profile
//! read shares (profiles-editor T2b), so what it pins is one counter per chat, not
//! one client per feature.
//!
//! The client is what carries the chat's `requestId` counter and the
//! capabilities its child reported, so these two facts - the same client for one
//! chat, a different one for another chat, and a new one after an open - are
//! what makes S8's "ONE requestId counter per chat" true. No child starts here:
//! the client only holds the channel, and nothing is written until a stop is
//! asked for.

use std::sync::Arc;

use gentle_app::ChatId;
use gentle_core::rpc::panel::CancelJobOutcome;
use gentle_core::rpc::{NoAnswer, SCHEMA};
use serde_json::{json, Value};

use super::fake::Reply;
use super::open;
use super::profile::{answering, stored_chat, wire, Asked};
use super::runtime;

#[test]
fn one_chat_keeps_one_desktop_client_and_another_chat_gets_its_own() {
    let (runtime, _spawner) = runtime();
    let one = ChatId::fresh();
    let other = ChatId::fresh();
    runtime.execute(open(&one));
    runtime.execute(open(&other));

    let first = runtime
        .desktop_client(&one)
        .expect("an open chat has a key");
    let again = runtime
        .desktop_client(&one)
        .expect("the same chat is still open");
    let theirs = runtime
        .desktop_client(&other)
        .expect("the other chat is open too");

    assert!(
        Arc::ptr_eq(&first, &again),
        "one client per chat: a stop and a profile read of the same chat share one counter"
    );
    assert!(
        !Arc::ptr_eq(&first, &theirs),
        "two chats never share a counter"
    );
}

#[test]
fn reopening_a_live_chat_keeps_its_desktop_client() {
    let (runtime, spawner) = runtime();
    let chat = ChatId::fresh();
    runtime.execute(open(&chat));
    let before = runtime.desktop_client(&chat).expect("the chat was opened");

    // Clicking an already-open chat only focuses it: the same child answers, so
    // the client's counter and the capabilities it cached still belong to it.
    // Dropping them would restart the requestId at desktop-1 (S8).
    runtime.execute(open(&chat));
    let after = runtime
        .desktop_client(&chat)
        .expect("the chat is still open");

    assert_eq!(spawner.started().len(), 1, "one child, not two");
    assert!(
        Arc::ptr_eq(&before, &after),
        "a focus-only open keeps the client, so the counter keeps growing"
    );
}

#[test]
fn a_new_child_gets_a_fresh_desktop_client() {
    let (runtime, spawner) = runtime();
    let chat = ChatId::fresh();
    runtime.execute(open(&chat));
    let before = runtime.desktop_client(&chat).expect("the chat was opened");

    // Close chat stops the child; opening the chat again starts a NEW one, and
    // capabilities belong to the child that reported them.
    runtime.execute(super::closing(&chat));
    runtime.execute(open(&chat));
    let after = runtime
        .desktop_client(&chat)
        .expect("the chat is open again");

    assert_eq!(spawner.started().len(), 2, "the reopen started a new child");
    assert!(
        !Arc::ptr_eq(&before, &after),
        "a new child is asked for its own capabilities, so it gets a new client"
    );
}

#[test]
fn a_chat_the_host_never_opened_has_no_desktop_client() {
    let (runtime, _spawner) = runtime();

    assert!(
        runtime.desktop_client(&ChatId::fresh()).is_none(),
        "no child, no channel: the stop degrades to nothing (S7)"
    );
}

fn capabilities(methods: &[&str]) -> Value {
    json!({
        "schema": SCHEMA,
        "command": "gentle:desktop",
        "widget": "gentle-desktop-rpc",
        "methods": methods,
        "events": ["jobs_update"],
    })
}

fn stopped_job() -> Value {
    json!({
        "id": "job-1",
        "label": "CI",
        "status": "stopped",
        "startedAt": 1000,
        "endedAt": 2000,
    })
}

#[test]
fn cancel_job_writes_the_desks_request_when_the_child_advertises_it() {
    let (rt, spawner, _events) =
        answering(Arc::new(|method: &str, _params: &Value| match method {
            "capabilities" => Reply::Data(capabilities(&["capabilities", "cancel_job"])),
            "cancel_job" => Reply::Data(json!({ "job": stopped_job() })),
            other => panic!("cancel never asks {other}"),
        }));
    let (chat, key) = stored_chat();
    rt.execute(open(&chat));

    let outcome = rt.cancel_job(&chat, "job-1");

    let CancelJobOutcome::Cancelled { job } = outcome else {
        panic!("the documented cancel answer is a cancel: {outcome:?}");
    };
    assert_eq!(job.id, "job-1");
    assert_eq!(job.status, "stopped");
    assert_eq!(
        wire(&spawner, &key),
        vec![
            Asked::of("desktop-1", "capabilities", json!({})),
            Asked::of(
                "desk-job-cancel-1",
                "cancel_job",
                json!({ "id": "job-1" })
            ),
        ],
        "capabilities once, then the desk's own cancel request"
    );
}

#[test]
fn cancel_job_is_not_written_when_the_child_does_not_advertise_it() {
    let (rt, spawner, _events) =
        answering(Arc::new(|method: &str, _params: &Value| match method {
            "capabilities" => Reply::Data(capabilities(&["capabilities"])),
            other => panic!("nothing past capabilities is written, got {other}"),
        }));
    let (chat, key) = stored_chat();
    rt.execute(open(&chat));

    assert_eq!(rt.cancel_job(&chat, "job-1"), CancelJobOutcome::Unsupported);
    assert_eq!(
        wire(&spawner, &key),
        vec![Asked::of("desktop-1", "capabilities", json!({}))],
        "support is never inferred"
    );
}

#[test]
fn cancel_job_of_a_chat_without_a_child_is_not_connected() {
    let (rt, _spawner) = runtime();
    let chat = ChatId::fresh();

    assert_eq!(
        rt.cancel_job(&chat, "job-1"),
        CancelJobOutcome::NoAnswer(NoAnswer::NotConnected)
    );
}

#[test]
fn a_refused_cancel_is_the_owners_own_code() {
    let (rt, _spawner, _events) =
        answering(Arc::new(|method: &str, _params: &Value| match method {
            "capabilities" => Reply::Data(capabilities(&["capabilities", "cancel_job"])),
            "cancel_job" => Reply::Refused { code: "not_found" },
            other => panic!("cancel never asks {other}"),
        }));
    let (chat, _key) = stored_chat();
    rt.execute(open(&chat));

    match rt.cancel_job(&chat, "ghost") {
        CancelJobOutcome::Rejected(error) => assert_eq!(error.code, "not_found"),
        other => panic!("a refusal is typed: {other:?}"),
    }
}

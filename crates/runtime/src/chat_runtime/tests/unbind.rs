//! Clearing this chat's SESSION profile binding from the Profile tab
//! (profile-management T5, S7).
//!
//! `clear_profile_binding` is the owner's own `/gentle:profiles clear`, and it is
//! not a store: it touches the session's own record, so it can only ever be this
//! chat's. Params are empty (the session IS the request), the answer names what
//! happened and which profile the session routes with afterwards, and the write is
//! followed by the same three reads a plain read makes - which is also what makes
//! the tab's own view (whose binding comes from the session file) the truth again.
//!
//! Nothing here starts a child: the scripted fake answers the channel, so the wire
//! itself - the method, its params, the ids and the order - is what is asserted.

use std::sync::{Arc, Mutex};

use gentle_core::rpc::profile_binding::{
    ClearBindingOutcome, ProfileBindingAnswerError, ProfileBindingKind, ProfileBindingOrigin,
    ProfileClearStatus, CLEAR_PROFILE_BINDING,
};
use gentle_core::rpc::{AnswerError, NoAnswer, SCHEMA};
use serde_json::{json, Value};

use super::fake::{FakeSpawner, Reply, Script};
use super::profile::{answering, stored_chat, wire};
use crate::chat_runtime::{ChatBindingClear, ChatRuntime, StoreRead};

/// The documented answer of one clear (`desktop-rpc.md:1547-1570`): the session
/// went back to what it started with, which named no profile.
fn cleared() -> Value {
    json!({
        "status": "cleared",
        "changed": true,
        "binding": {"kind": "inherited", "profile": null, "origin": null}
    })
}

/// The `get_config` answer of one store, as the child holds it.
fn store_answer(store: &str) -> Value {
    match store {
        "profiles" => json!({
            "store": "profiles",
            "scope": "global",
            "readOnly": false,
            "status": "ok",
            "revision": "sha256:profiles",
            "value": {
                "kind": "gentle-pi.agent_model_profiles",
                "version": 1,
                "active": "team",
                "profiles": {"team": {"orchestrator": {"model": "openai/gpt-big"}}}
            },
            "layers": [{ "source": "global", "status": "ok" }],
            "writeTargets": [{
                "target": "global",
                "status": "ok",
                "writeRevision": "sha256:profiles-write",
            }],
        }),
        "profile_fallbacks" => json!({
            "store": "profile_fallbacks",
            "scope": "global",
            "readOnly": false,
            "status": "ok",
            "revision": "sha256:fallbacks",
            "value": {"kind": "gentle-pi.profile_model_fallbacks", "version": 1, "profiles": {}},
            "layers": [{ "source": "global", "status": "ok" }],
            "writeTargets": [{
                "target": "global",
                "status": "ok",
                "writeRevision": "sha256:fallbacks-write",
            }],
        }),
        "pins" => json!({
            "store": "pins",
            "scope": "local+repo",
            "readOnly": false,
            "status": "ok",
            "revision": "sha256:pins",
            "value": {"resolved": false, "invalid": [], "stale": []},
            "layers": [],
            "writeTargets": [],
        }),
        other => panic!("the clear never asks {other:?}"),
    }
}

/// The child a clear talks to: the answer it gives the method (or the refusal it
/// gives instead), and every `clear_profile_binding` params it was given.
type ScriptedChild = (Script, Arc<Mutex<Vec<Value>>>);

/// A child whose contract lists the clear, answering `answer` - or refusing with
/// `refusal`. Any other method (`set_config` included) is a test failure: a clear
/// writes no store.
fn scripted(answer: Reply, refusal: Option<&'static str>) -> ScriptedChild {
    let asked: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&asked);
    let script: Script = Arc::new(move |method: &str, params: &Value| match method {
        "capabilities" => Reply::Data(json!({
            "schema": SCHEMA,
            "command": "gentle:desktop",
            "widget": "gentle-desktop-rpc",
            "methods": ["capabilities", "get_config", "set_config", CLEAR_PROFILE_BINDING],
            "events": ["config_changed", "profile_binding_changed"],
        })),
        "get_config" => Reply::Data(store_answer(params["store"].as_str().unwrap_or_default())),
        CLEAR_PROFILE_BINDING => {
            seen.lock().unwrap().push(params.clone());
            match refusal {
                Some(code) => Reply::Refused { code },
                None => answer.clone(),
            }
        }
        other => panic!("the clear writes no store and never applies: it never asks {other}"),
    });
    (script, asked)
}

/// The chat these tests clear for, already open on the scripted child.
fn opened(
    script: Script,
) -> (
    ChatRuntime,
    Arc<FakeSpawner>,
    gentle_app::ChatId,
    std::sync::mpsc::Receiver<gentle_backend::chat_host::TaggedEvent>,
) {
    let (runtime, spawner, events) = answering(script);
    let (chat, _key) = stored_chat();
    runtime.execute(super::open(&chat));
    (runtime, spawner, chat, events)
}

/// The methods one clear asked, in order, as `method` or `method:store`.
fn asked(spawner: &FakeSpawner) -> Vec<String> {
    let (_chat, key) = stored_chat();
    wire(spawner, &key)
        .iter()
        .map(|asked| match asked.method.as_str() {
            "get_config" => format!(
                "get_config:{}",
                asked.params["store"].as_str().unwrap_or_default()
            ),
            other => other.to_owned(),
        })
        .collect()
}

#[test]
fn the_clear_sends_exactly_the_owners_method_with_no_params() {
    let (script, asked_with) = scripted(Reply::Data(cleared()), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let clear = runtime.clear_chat_profile_binding(&chat);

    assert!(
        matches!(&clear.result, ClearBindingOutcome::Cleared(answer) if answer.changed),
        "{clear:?}"
    );
    assert_eq!(
        asked_with.lock().unwrap().clone(),
        vec![json!({})],
        "params must be an empty object: the session IS the request"
    );
    assert_eq!(
        asked(&spawner),
        [
            "capabilities",
            CLEAR_PROFILE_BINDING,
            "get_config:profiles",
            "get_config:profile_fallbacks",
            "get_config:pins"
        ],
        "the owner's method, then the same three reads a plain read makes"
    );
}

#[test]
fn the_clear_never_writes_a_store() {
    let (script, _asked_with) = scripted(Reply::Data(cleared()), None);
    let (runtime, spawner, chat, _events) = opened(script);

    runtime.clear_chat_profile_binding(&chat);

    let (_chat, key) = stored_chat();
    assert!(
        !wire(&spawner, &key)
            .iter()
            .any(|asked| asked.method == "set_config"),
        "S7: the binding lives in the session record, so no store is written"
    );
}

#[test]
fn the_answer_is_followed_by_the_re_read_and_its_ids_continue_the_chats_own_sequence() {
    let (script, _asked_with) = scripted(Reply::Data(cleared()), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let clear = runtime.clear_chat_profile_binding(&chat);

    let Some(read) = clear.read.as_ref() else {
        panic!("an answer that ran re-reads: {clear:?}");
    };
    assert!(
        matches!(read.profiles, StoreRead::Read(_)),
        "the re-read is the same three stores a plain read asks: {clear:?}"
    );
    let (_chat, key) = stored_chat();
    let ids: Vec<String> = wire(&spawner, &key)
        .iter()
        .map(|asked| asked.id.clone())
        .collect();
    assert_eq!(
        ids,
        [
            "desktop-1",
            "desktop-2",
            "desktop-3",
            "desktop-4",
            "desktop-5"
        ],
        "the chat's ONE client numbers the clear and the re-read"
    );
}

#[test]
fn the_answer_names_the_binding_the_session_routes_with_afterwards() {
    let answer = json!({
        "status": "cleared",
        "changed": true,
        "binding": {"kind": "inherited", "profile": "team", "origin": "global"}
    });
    let (script, _asked_with) = scripted(Reply::Data(answer), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let clear = runtime.clear_chat_profile_binding(&chat);

    let ClearBindingOutcome::Cleared(answer) = clear.result else {
        panic!("the documented answer is a clear: {clear:?}");
    };
    assert_eq!(answer.status, ProfileClearStatus::Cleared);
    assert_eq!(answer.binding.kind, ProfileBindingKind::Inherited);
    assert_eq!(answer.binding.profile.as_deref(), Some("team"));
    assert_eq!(answer.binding.origin, Some(ProfileBindingOrigin::Global));
}

#[test]
fn a_warned_clear_is_its_own_answer_and_still_re_reads() {
    let mut warned = cleared();
    warned["status"] = json!("not_cleared");
    let (script, _asked_with) = scripted(Reply::Data(warned), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let clear = runtime.clear_chat_profile_binding(&chat);

    assert!(
        matches!(clear.result, ClearBindingOutcome::NotCleared(_)),
        "the owner's own warning is reported as itself: {clear:?}"
    );
    assert!(
        clear.read.is_some(),
        "it answered, so the binding may have moved: the tab re-reads"
    );
}

#[test]
fn an_owner_that_is_busy_writes_nothing_and_re_reads_nothing() {
    let (script, asked_with) = scripted(Reply::Data(cleared()), Some("profile_apply_busy"));
    let (runtime, spawner, chat, _events) = opened(script);

    let clear = runtime.clear_chat_profile_binding(&chat);

    assert!(
        matches!(&clear.result, ClearBindingOutcome::Busy(error) if error.code == "profile_apply_busy"),
        "{clear:?}"
    );
    assert_eq!(
        asked_with.lock().unwrap().len(),
        1,
        "the refusal is an answer, so it is not retried"
    );
    assert_eq!(
        clear.read, None,
        "nothing ran, so there is nothing to re-read"
    );
    assert_eq!(
        asked(&spawner),
        ["capabilities", CLEAR_PROFILE_BINDING],
        "and no store is read after a clear that did not happen"
    );
}

#[test]
fn a_child_that_does_not_advertise_the_method_is_never_asked() {
    let asked_with: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let _seen = Arc::clone(&asked_with);
    let script: Script = Arc::new(move |method: &str, _params: &Value| match method {
        "capabilities" => Reply::Data(json!({
            "schema": SCHEMA,
            "methods": ["capabilities", "get_config"],
        })),
        other => panic!("the clear never asks {other}"),
    });
    let (runtime, spawner, chat, _events) = opened(script);

    let clear = runtime.clear_chat_profile_binding(&chat);

    assert_eq!(clear.result, ClearBindingOutcome::Unsupported);
    assert_eq!(
        asked(&spawner),
        ["capabilities"],
        "a method the child does not advertise is never written"
    );
    assert_eq!(clear.read, None);
}

#[test]
fn an_answer_this_contract_does_not_read_is_reported_and_re_reads_nothing() {
    let (script, _asked_with) = scripted(Reply::Data(json!({"status": "cleared"})), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let clear = runtime.clear_chat_profile_binding(&chat);

    assert_eq!(
        clear.result,
        ClearBindingOutcome::UnexpectedAnswer(ProfileBindingAnswerError::Field(
            AnswerError::MissingField { field: "changed" }
        ))
    );
    assert_eq!(
        clear.read, None,
        "an answer this contract cannot read says nothing about the store"
    );
}

#[test]
fn a_chat_with_no_child_answers_the_not_connected_reason_and_re_reads_nothing() {
    let (runtime, spawner, _events) = answering(Arc::new(|method: &str, _params: &Value| {
        panic!("a chat with no child is never asked {method}")
    }));
    let chat = gentle_app::ChatId::fresh();

    let clear: ChatBindingClear = runtime.clear_chat_profile_binding(&chat);

    assert_eq!(
        clear.result,
        ClearBindingOutcome::NoAnswer(NoAnswer::NotConnected)
    );
    assert_eq!(clear.read, None);
    assert!(spawner.started().is_empty(), "no child was started for it");
}

#[test]
fn the_answer_that_ran_matches_the_state_the_read_reports() {
    let (script, _asked_with) = scripted(Reply::Data(cleared()), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let clear = runtime.clear_chat_profile_binding(&chat);

    let Some(read) = clear.read.clone() else {
        panic!("the clear re-reads: {clear:?}");
    };
    let StoreRead::Read(profiles) = &read.profiles else {
        panic!("the profiles store answered: {clear:?}");
    };
    assert_eq!(
        profiles.active.as_deref(),
        Some("team"),
        "a clear changes no profile's definition and moves no default"
    );
}

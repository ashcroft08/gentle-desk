//! The desktop RPC channel over a real [`ChatHost`](super::super::ChatHost):
//! a fake child receives the prompt and pushes the widget frame, so the prompt
//! routing, the correlation and the bounded wait are proven with no process
//! behind them. The maintainer's real-child probe is T1 of the feature doc.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use gentle_core::rpc::helper_stop::{stop_helper, StopOutcome};
use gentle_core::rpc::panel::{read_section, PanelMethod, PanelOutcome};
use gentle_core::rpc::{
    decode_line, ChannelReply, DesktopChannel, DesktopClient, DesktopOutcome, DesktopRequest,
    NoAnswer,
};
use serde_json::json;

use super::*;
use crate::chat_host::tests::fake::{FakeChild, FakeSpawner, WAIT};
use crate::chat_host::{Limits, ManualClock};
use crate::process::ProcessEvent;

/// The answer the channel spec documents for `get_config` (`desktop-46`).
const DOC_ANSWER: &str = concat!(
    r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"response","requestId":"desktop-46","#,
    r#""ok":true,"data":{"store":"profiles","scope":"global","readOnly":false,"#,
    r#""status":"ok","revision":"sha256:1f0c8c0f5bd34a1e27f4ba6d0f9c2f5b"}}"#,
);

/// A widget the desktop channel does not own.
const HELPERS_WIDGET: &str = concat!(
    r#"{"type":"extension_ui_request","id":"ui-2","method":"setWidget","#,
    r#""widgetKey":"gentle-agents","widgetLines":["{}"]}"#,
);

fn chat() -> ChatKey {
    ChatKey::Saved(PathBuf::from("c:/sessions/desktop.jsonl"))
}

fn host_with(spawner: &Arc<FakeSpawner>) -> Arc<ChatHost> {
    Arc::new(ChatHost::with_parts(
        Limits::default(),
        spawner.clone(),
        Arc::new(ManualClock::new()),
    ))
}

/// One interactive host with the chat's child already up.
fn live(interactive: bool) -> (Arc<FakeSpawner>, Arc<ChatHost>) {
    let spawner = Arc::new(if interactive {
        FakeSpawner::new().with_interactive()
    } else {
        FakeSpawner::new()
    });
    let host = host_with(&spawner);
    host.open(chat()).expect("the child starts");
    (spawner, host)
}

fn get_config() -> DesktopRequest {
    DesktopRequest::new("desktop-46", "get_config", json!({"store": "profiles"}))
        .expect("the documented request")
}

/// One `setWidget` frame, as pi builds it, carrying `payload` as its one line.
fn frame(payload: &str) -> ProcessEvent {
    let frame = json!({
        "type": "extension_ui_request",
        "id": "ui-1",
        "method": "setWidget",
        "widgetKey": "gentle-desktop-rpc",
        "widgetLines": [payload],
    });
    ProcessEvent::Output(decode_line(&frame.to_string()))
}

fn output(line: &str) -> ProcessEvent {
    ProcessEvent::Output(decode_line(line))
}

/// Waits until the child has been written the prompt, so a frame pushed next
/// is never faster than the registration that must catch it.
fn wait_for_prompt(child: &FakeChild) {
    let deadline = Instant::now() + WAIT;
    while child.commands().is_empty() {
        assert!(Instant::now() < deadline, "the prompt was never written");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Asks on its own thread and hands back the reply once the test says so.
fn ask_in_background(
    channel: HostDesktopChannel,
    request: DesktopRequest,
) -> thread::JoinHandle<ChannelReply> {
    thread::spawn(move || DesktopChannel::exchange(&channel, &request))
}

#[test]
fn a_request_that_names_its_own_deadline_is_bounded_by_it() {
    // packages-status T4, S7: pi's `refresh: true` is bounded at 15 s by the
    // shell, so the explicit check names its own bound instead of failing inside
    // the channel's 5 s default. The named deadline is the one that is used, on a
    // channel whose own default is untouched.
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());
    let channel = host.desktop_channel(chat());
    let deadline = Duration::from_millis(50);

    let asked = Instant::now();
    let reply = DesktopChannel::exchange_within(&channel, &get_config(), deadline);
    let bounded_for = asked.elapsed();

    assert_eq!(reply, ChannelReply::Timeout);
    assert!(
        bounded_for < Duration::from_secs(1),
        "the ask must be bounded by the deadline it NAMED, took {bounded_for:?}"
    );
    // The prompt was still written: the bound cuts the WAIT, never the request.
    wait_for_commands(&child, 1);
    assert_eq!(child.commands(), vec![get_config().command()]);
    assert!(
        lock(&host.desktop.waits).is_empty(),
        "a timed-out exchange must leave no waiter behind"
    );
}

#[test]
fn the_prompt_reaches_the_child_and_its_widget_answers_it() {
    let (spawner, host) = live(true);
    let request = get_config();
    let child = spawner.child(&chat());

    let asker = ask_in_background(
        host.desktop_channel(chat()).with_deadline(WAIT),
        request.clone(),
    );
    wait_for_prompt(&child);

    // An ordinary pi prompt, the documented `/gentle:desktop {json}` message.
    assert_eq!(child.commands(), vec![request.command()]);

    child.push(frame(DOC_ANSWER));

    assert_eq!(
        asker.join().expect("the asker ends"),
        ChannelReply::Widget(DOC_ANSWER.to_owned())
    );
    // Observing it did not steal it: the app's one stream still carries the
    // frame, and the reducer drops it as another extension's widget.
    let tagged = host
        .recv_timeout(WAIT)
        .expect("the frame still reaches the app");
    assert_eq!(tagged.key, chat());
    assert_eq!(tagged.event, frame(DOC_ANSWER));
}

#[test]
fn a_write_that_blocks_past_the_deadline_times_out_and_leaves_no_waiter() {
    let (blocked, gate) = FakeSpawner::with_blocked_writes(chat());
    let spawner = Arc::new(blocked.with_interactive());
    let host = host_with(&spawner);
    host.open(chat()).expect("the child starts");
    let deadline = Duration::from_millis(50);
    let channel = host.desktop_channel(chat()).with_deadline(deadline);

    let (replies, replied) = std::sync::mpsc::channel();
    let asker = thread::spawn(move || {
        let _ = replies.send(DesktopChannel::exchange(&channel, &get_config()));
    });
    // The child has stopped reading: the write is parked inside its pipe.
    gate.wait_until_parked(1);
    let asked = Instant::now();
    let reply = replied.recv_timeout(deadline * 10);
    let blocked_for = asked.elapsed();
    // Released before asserting, so a failing run leaves no parked thread.
    gate.release();

    // A child that ignores the command degrades to today's timeout instead of
    // hanging the caller past the exchange's own deadline.
    assert_eq!(
        reply.expect("the exchange must not block past its deadline"),
        ChannelReply::Timeout
    );
    assert!(
        blocked_for < deadline * 10,
        "a blocked write must be bounded by the deadline, took {blocked_for:?}"
    );
    assert!(
        lock(&host.desktop.waits).is_empty(),
        "a timed-out exchange must leave no waiter behind"
    );
    asker.join().expect("the asker ends");
}

#[test]
fn a_child_that_ignores_the_prompt_times_out_on_a_bounded_wait() {
    let (spawner, host) = live(true);
    let request = get_config();
    let channel = host
        .desktop_channel(chat())
        .with_deadline(Duration::from_millis(50));

    assert_eq!(
        DesktopChannel::exchange(&channel, &request),
        ChannelReply::Timeout
    );
    // The prompt was written, and the child simply never answered: today's
    // behaviour, with nothing broken and nothing visible. The write runs on a
    // short-lived thread of its own inside the exchange's deadline, so on a busy
    // machine the 50 ms can be over before that thread was scheduled: wait for
    // the write (bounded) instead of reading the child at that very instant.
    let child = spawner.child(&chat());
    wait_for_commands(&child, 1);
    assert_eq!(child.commands(), vec![request.command()]);
}

#[test]
fn a_host_without_the_interactive_marker_is_inactive_and_writes_nothing() {
    let (spawner, host) = live(false);

    assert!(!host.interactive());
    assert_eq!(
        DesktopChannel::exchange(&host.desktop_channel(chat()), &get_config()),
        ChannelReply::Inactive
    );
    assert!(spawner.child(&chat()).commands().is_empty());
}

#[test]
fn a_chat_with_no_live_child_is_closed() {
    let spawner = Arc::new(FakeSpawner::new().with_interactive());
    let host = host_with(&spawner);

    assert!(host.interactive());
    assert_eq!(
        DesktopChannel::exchange(&host.desktop_channel(chat()), &get_config()),
        ChannelReply::Closed
    );
}

#[test]
fn a_widget_for_another_request_id_is_not_the_answer() {
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());
    let mut answer = String::from(DOC_ANSWER);
    answer = answer.replace("desktop-46", "desktop-999");

    let asker = ask_in_background(
        host.desktop_channel(chat())
            .with_deadline(Duration::from_millis(100)),
        get_config(),
    );
    wait_for_prompt(&child);
    child.push(frame(&answer));

    assert_eq!(asker.join().expect("the asker ends"), ChannelReply::Timeout);
}

#[test]
fn another_extensions_widget_is_not_the_answer() {
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());

    let asker = ask_in_background(
        host.desktop_channel(chat()).with_deadline(WAIT),
        get_config(),
    );
    wait_for_prompt(&child);
    child.push(output(HELPERS_WIDGET));
    child.push(frame(DOC_ANSWER));

    assert_eq!(
        asker.join().expect("the asker ends"),
        ChannelReply::Widget(DOC_ANSWER.to_owned())
    );
}

#[test]
fn a_child_that_closes_wakes_the_waiter_instead_of_waiting_out_the_deadline() {
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());

    let asker = ask_in_background(
        host.desktop_channel(chat()).with_deadline(WAIT),
        get_config(),
    );
    wait_for_prompt(&child);

    let pushed = Instant::now();
    child.push(ProcessEvent::Closed);

    assert_eq!(asker.join().expect("the asker ends"), ChannelReply::Closed);
    assert!(
        pushed.elapsed() < WAIT,
        "a closed child must not wait out the deadline"
    );
}

#[test]
fn a_client_over_the_real_host_degrades_silently() {
    let (_, host) = live(false);
    let mut client = DesktopClient::new(host.desktop_channel(chat()));

    assert_eq!(
        client.connect(),
        DesktopOutcome::NoAnswer(NoAnswer::Inactive)
    );
}

#[test]
fn a_client_over_a_child_that_never_answers_times_out_silently() {
    let (_, host) = live(true);
    let mut client = DesktopClient::new(
        host.desktop_channel(chat())
            .with_deadline(Duration::from_millis(50)),
    );

    assert_eq!(
        client.connect(),
        DesktopOutcome::NoAnswer(NoAnswer::TimedOut)
    );
}

#[test]
fn a_client_reads_the_documented_answer_from_the_real_host() {
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());

    // The client asks `capabilities` first; this child answers with the
    // documented contract, from the fake child's own frame.
    let answer = concat!(
        r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"response","requestId":"desktop-1","#,
        r#""ok":true,"data":{"schema":"gentle-shell.desktop-rpc/v1","command":"gentle:desktop","#,
        r#""widget":"gentle-desktop-rpc","methods":["capabilities","get_config"],"#,
        r#""events":["config_changed"]}}"#,
    );
    let mut client = DesktopClient::new(host.desktop_channel(chat()).with_deadline(WAIT));
    let asker = thread::spawn(move || client.connect());

    wait_for_prompt(&child);
    child.push(frame(answer));

    assert!(matches!(
        asker.join().expect("the asker ends"),
        DesktopOutcome::Data { request_id, .. } if request_id == "desktop-1"
    ));
}

// ---------------------------------------------------------------------------
// Stopping one delegated helper (helper-stop T3): the same channel, one method
// deeper. The child is the fake one above; nothing here starts a process.
// ---------------------------------------------------------------------------

/// The contract this child reports: the subagents slice advertised.
const CAPABILITIES_ANSWER: &str = concat!(
    r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"response","requestId":"desktop-1","#,
    r#""ok":true,"data":{"schema":"gentle-shell.desktop-rpc/v1","command":"gentle:desktop","#,
    r#""widget":"gentle-desktop-rpc","methods":["capabilities","list_subagents","#,
    r#""cancel_subagent"],"events":["agents_update"]}}"#,
);

/// The answer the channel documents for a cancel it accepted.
const CANCEL_ANSWER: &str = concat!(
    r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"response","requestId":"desktop-2","#,
    r#""ok":true,"data":{"agent":{"id":"h1","agent":"worker","status":"cancelled"}}}"#,
);

/// The typed refusal the channel documents for an id it cannot find.
const NOT_FOUND_ANSWER: &str = concat!(
    r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"response","requestId":"desktop-2","#,
    r#""ok":false,"error":{"code":"not_found","message":"No subagent h1 in this session"}}"#,
);

/// The contract of a child that has no subagents slice.
const CAPABILITIES_WITHOUT_CANCEL: &str = concat!(
    r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"response","requestId":"desktop-1","#,
    r#""ok":true,"data":{"schema":"gentle-shell.desktop-rpc/v1","methods":["capabilities"],"#,
    r#""events":[]}}"#,
);

/// Waits until the child was written `count` commands, so a frame pushed next is
/// never faster than the registration that must catch it.
fn wait_for_commands(child: &FakeChild, count: usize) {
    let deadline = Instant::now() + WAIT;
    while child.commands().len() < count {
        assert!(
            Instant::now() < deadline,
            "the child was only written {} commands",
            child.commands().len()
        );
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_helper_stop_writes_the_documented_cancel_subagent_request() {
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());
    let mut client = DesktopClient::new(host.desktop_channel(chat()).with_deadline(WAIT));
    let stopper = thread::spawn(move || stop_helper(&mut client, "h1"));

    // The client's first call of the session: capabilities.
    wait_for_commands(&child, 1);
    child.push(frame(CAPABILITIES_ANSWER));
    // Then the cancel itself, with the exact body the contract accepts.
    wait_for_commands(&child, 2);
    let asked = child.commands();
    let message = asked[1].prompt_text().expect("a prompt");
    let envelope = message
        .strip_prefix("/gentle:desktop ")
        .expect("the desktop command prefix");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(envelope).expect("one JSON envelope"),
        json!({
            "schema": "gentle-shell.desktop-rpc/v1",
            "requestId": "desktop-2",
            "method": "cancel_subagent",
            "params": { "id": "h1" },
        }),
        "the request body is exactly the id, and never another key"
    );

    child.push(frame(CANCEL_ANSWER));

    assert_eq!(
        stopper.join().expect("the stopper ends"),
        StopOutcome::Stopped
    );
}

#[test]
fn a_not_found_answer_is_a_typed_refusal_and_not_a_stop() {
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());
    let mut client = DesktopClient::new(host.desktop_channel(chat()).with_deadline(WAIT));
    let stopper = thread::spawn(move || stop_helper(&mut client, "h1"));

    wait_for_commands(&child, 1);
    child.push(frame(CAPABILITIES_ANSWER));
    wait_for_commands(&child, 2);
    child.push(frame(NOT_FOUND_ANSWER));

    match stopper.join().expect("the stopper ends") {
        StopOutcome::Rejected(error) => assert_eq!(error.code, "not_found"),
        other => panic!("expected the typed refusal, got {other:?}"),
    }
}

#[test]
fn a_child_without_the_method_is_never_written_the_cancel() {
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());
    let mut client = DesktopClient::new(host.desktop_channel(chat()).with_deadline(WAIT));
    let stopper = thread::spawn(move || stop_helper(&mut client, "h1"));

    wait_for_commands(&child, 1);
    child.push(frame(CAPABILITIES_WITHOUT_CANCEL));

    assert_eq!(
        stopper.join().expect("the stopper ends"),
        StopOutcome::Unsupported
    );
    let asked = child.commands();
    assert_eq!(
        asked.len(),
        1,
        "nothing past the capabilities ask was written to the child"
    );
}

#[test]
fn a_stop_for_a_chat_with_no_child_degrades_silently() {
    // Not opened: the chat has no child, so no request is written and the caller
    // gets today's behaviour (no stop possible), never an error the user sees.
    let spawner = Arc::new(FakeSpawner::new().with_interactive());
    let host = host_with(&spawner);
    let mut client = DesktopClient::new(host.desktop_channel(chat()).with_deadline(WAIT));

    assert_eq!(
        stop_helper(&mut client, "h1"),
        StopOutcome::NoAnswer(NoAnswer::NotConnected)
    );
}

// ---------------------------------------------------------------------------
// The status panel (status-panel T1, S4-S8): the reads the panel needs, over
// the same channel, and the events the child pushes on its own. The child is
// still the fake one: nothing here starts a process.
// ---------------------------------------------------------------------------

/// The contract a child of the panel's generation reports.
const PANEL_CAPABILITIES: &str = concat!(
    r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"response","requestId":"desktop-1","#,
    r#""ok":true,"data":{"schema":"gentle-shell.desktop-rpc/v1","command":"gentle:desktop","#,
    r#""widget":"gentle-desktop-rpc", "#,
    r#""methods":["capabilities","get_snapshot","get_changes","list_jobs","get_review_mode"],"#,
    r#""events":["session_snapshot","jobs_update","review_mode_changed"]}}"#,
);

/// The answer to the desk's own snapshot read: its request id is the desk's, and
/// its `review` member is the FEED's sidebar state (`{state, label, scope}`), the
/// shape a real child projects there - never `get_review_mode`'s mode.
const SNAPSHOT_ANSWER: &str = concat!(
    r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"response","#,
    r#""requestId":"desk-panel-get_snapshot-1","ok":true,"data":{"todo":{"items":["#,
    r#"{"id":7,"title":"Wire the panel","state":"in_progress","note":null}],"#,
    r#""progress":{"done":0,"total":1,"open":1},"current":"Wire the panel","#,
    r#""truncated":false},"review":{"state":"ready","label":"Not reviewed yet","#,
    r#""scope":"Candidate scope unavailable"}}}"#,
);

/// One event the panel knows, pushed by the child on its own.
const JOBS_EVENT: &str = concat!(
    r#"{"schema":"gentle-shell.desktop-rpc/v1","kind":"event","seq":4,"#,
    r#""event":"jobs_update","data":{"jobs":[{"id":"job-1","label":"cargo test","#,
    r#""status":"running","startedAt":1765000000000}]}}"#,
);

/// The envelope one prompt carries, as the channel writes it.
fn envelope(command: &gentle_core::rpc::RpcCommand) -> serde_json::Value {
    let message = command.prompt_text().expect("a prompt");
    let body = message
        .strip_prefix("/gentle:desktop ")
        .expect("the desktop command prefix");
    serde_json::from_str(body).expect("one JSON envelope")
}

#[test]
fn the_desks_panel_read_writes_the_documented_snapshot_request() {
    // S4-S8: the read the panel primes itself with is the channel's own
    // `get_snapshot`, naming exactly the five sections the panel projects, under
    // the request id the desk's fold reads the method back out of. It runs over
    // the host's own channel, through the same typed read the shell uses.
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());
    let reader = {
        let host = Arc::clone(&host);
        thread::spawn(move || {
            let mut client = DesktopClient::new(host.desktop_channel(chat()));
            read_section(&mut client, PanelMethod::Snapshot)
        })
    };

    wait_for_commands(&child, 1);
    child.push(frame(PANEL_CAPABILITIES));
    wait_for_commands(&child, 2);

    let asked = child.commands();
    let request = envelope(&asked[1]);
    assert_eq!(request["method"], "get_snapshot");
    assert_eq!(
        request["params"],
        json!({ "sections": ["todo", "changes", "jobs", "review", "agents"] }),
        "a panel read asks for the five sections and nothing else"
    );
    assert_eq!(
        request["requestId"], "desk-panel-get_snapshot-1",
        "the desk names its own request, because an answer carries no method"
    );

    child.push(frame(SNAPSHOT_ANSWER));

    let PanelOutcome::Answered(panel) = reader.join().expect("the reader ends") else {
        panic!("the documented answer is an answer");
    };
    let todo = panel.todo.expect("the section the answer carried");
    assert_eq!(todo.items[0].title, "Wire the panel");
    assert_eq!(todo.current.as_deref(), Some("Wire the panel"));
    assert!(
        panel.review.is_none(),
        "a snapshot's `review` member is the feed's sidebar state, not the mode"
    );
}

#[test]
fn an_event_the_panel_knows_answers_nothing_and_still_reaches_the_app() {
    // S8: the desk's channel carries the events it now knows. An event never
    // answers a waiting read (it carries a seq, not a request id), and observing
    // it does not take it from the app's one stream.
    let (spawner, host) = live(true);
    let child = spawner.child(&chat());
    let reader = {
        let host = Arc::clone(&host);
        thread::spawn(move || {
            let mut client = DesktopClient::new(host.desktop_channel(chat()));
            read_section(&mut client, PanelMethod::Snapshot)
        })
    };

    wait_for_commands(&child, 1);
    child.push(frame(PANEL_CAPABILITIES));
    wait_for_commands(&child, 2);

    // The event arrives between the request and its answer.
    child.push(frame(JOBS_EVENT));
    child.push(frame(SNAPSHOT_ANSWER));

    let PanelOutcome::Answered(panel) = reader.join().expect("the reader ends") else {
        panic!("the event must not steal the answer");
    };
    assert_eq!(panel.todo.expect("the section").items.len(), 1);

    // Both frames still reached the app, in the order the child wrote them,
    // after the capabilities frame that started the exchange.
    let mut seen = Vec::new();
    for _ in 0..3 {
        let tagged = host.recv_timeout(WAIT).expect("a frame of the exchange");
        assert_eq!(tagged.key, chat());
        seen.push(tagged.event);
    }
    assert_eq!(
        seen,
        vec![
            frame(PANEL_CAPABILITIES),
            frame(JOBS_EVENT),
            frame(SNAPSHOT_ANSWER),
        ],
        "the app's one stream carries every frame, in the child's own order"
    );
}

#[test]
fn a_panel_read_of_a_chat_with_no_child_is_a_typed_no_answer() {
    // Not opened: no request is written, and the caller gets the channel's own
    // silent degradation instead of a panic or a wait.
    let spawner = Arc::new(FakeSpawner::new().with_interactive());
    let host = host_with(&spawner);

    let mut client = DesktopClient::new(host.desktop_channel(chat()));
    assert_eq!(
        read_section(&mut client, PanelMethod::Review),
        PanelOutcome::NoAnswer(NoAnswer::NotConnected)
    );
    assert!(
        spawner.spawned_keys().is_empty(),
        "nothing was started to answer a read of a chat that is not open"
    );
}

//! Independent verifier probes for T3 (odd/tasks/stream-perf.md, S3/S7):
//! the user-message index through the REAL coalesced pump, in the T1 probe
//! style - a recorder over `EmitGate`, no child, no window, no file.
//!
//! They pin the one risk the held index buys its bytes with: the slice that
//! carries the index must never be a DROPPED intermediate of the coalescer
//! (S3's gate omits the index from later pushes, and T1 drops superseded
//! slices), and the index tracker must never believe it delivered what the
//! web never received.

#![allow(clippy::redundant_closure, clippy::unnecessary_cast)]

mod pump_seam;

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gentle_app::{ChatId, Input, Intent};
use gentle_core::rpc::{decode_line, AssistantMessageEvent, Decoded, RpcEvent, RpcMessage};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::coalesce::EmitGate;
use gentle_desk_lib::contract::{UserIndexEntryView, UserIndexView, ViewState};
use gentle_desk_lib::events::pump_coalesced;
use gentle_runtime::chat_runtime::Converted;
use pump_seam::open_stored;
use serde_json::json;

/// How long a wait for a push may take before the probe fails.
const WAIT_LIMIT: Duration = Duration::from_secs(15);

/// A window far longer than the scripted burst, so every fold after the first
/// is a PENDING fold: the slice a fold would have shown is superseded by the
/// trailing flush, which is exactly where a lost index would hide (S3 x T1).
const WIDE_WINDOW: Duration = Duration::from_secs(5);

/// A recorder gate: every slice it shows is kept, optionally failing the FIRST
/// emit the way a closed window would.
struct Recorder {
    gate: Arc<EmitGate>,
    shown: Arc<Mutex<Vec<ViewState>>>,
}

impl Recorder {
    fn new(window: Duration) -> Self {
        Self::failing_first(window, false)
    }

    fn failing_first(window: Duration, fail_first: bool) -> Self {
        let gate = EmitGate::with_window(window);
        let shown = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&shown);
        let failed = Mutex::new(!fail_first);
        gate.install(Arc::new(move |view: &ViewState| {
            let mut first = failed.lock().expect("failed mutex");
            if !*first {
                *first = true;
                return Err("window gone".to_owned());
            }
            record.lock().expect("shown mutex").push(view.clone());
            Ok(())
        }));
        Self { gate, shown }
    }

    fn views(&self) -> Vec<ViewState> {
        self.shown.lock().expect("shown mutex").clone()
    }

    /// Waits until at least one slice was recorded (the pump has ended by then:
    /// its source is closed and joined), and answers them.
    fn views_recorded(&self) -> Vec<ViewState> {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let views = self.views();
            if !views.is_empty() {
                return views;
            }
            assert!(Instant::now() < deadline, "no push was ever recorded");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// The `get_messages` answer a chat's child sends, as a pump-fed event.
fn history(chat: &ChatId, rows: &[(&str, &str)]) -> Converted {
    let messages: Vec<serde_json::Value> = rows
        .iter()
        .map(|(role, text)| json!({ "role": role, "content": [{ "type": "text", "text": text }] }))
        .collect();
    let answer = json!({
        "type": "response",
        "command": "get_messages",
        "success": true,
        "data": { "messages": messages },
    })
    .to_string();
    let event = match decode_line(&answer) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    };
    Converted::Input(Input::ChatEvent {
        chat: chat.clone(),
        event,
    })
}

fn message_start(chat: &ChatId) -> Converted {
    Converted::Input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::MessageStart(RpcMessage {
            role: "assistant".to_owned(),
            raw: serde_json::json!({}),
        }),
    })
}

fn delta(chat: &ChatId, text: &str) -> Converted {
    Converted::Input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::MessageUpdate(AssistantMessageEvent::TextDelta {
            content_index: 0,
            delta: text.to_owned(),
        }),
    })
}

/// Spawns the coalesced pump over `holder` with `recorder`'s gate, and answers
/// the channel to feed it with.
fn spawned(
    holder: &Arc<AppStateHolder>,
    recorder: &Recorder,
) -> (
    std::sync::mpsc::Sender<Converted>,
    std::thread::JoinHandle<()>,
) {
    let (source, receiver) = channel();
    let gate = Arc::clone(&recorder.gate);
    let runner = {
        let holder = Arc::clone(holder);
        std::thread::spawn(move || pump_coalesced(receiver, &holder, None, gate))
    };
    (source, runner)
}

/// The index carried by the LAST slice that carried one.
fn last_index_carried(views: &[ViewState]) -> Option<UserIndexView> {
    views.iter().rev().find_map(|view| view.user_index.clone())
}

/// The chat's stored session, one prompt sent, so the index exists at a
/// revision the tracker already believes was delivered.
fn prepared() -> (Arc<AppStateHolder>, ChatId) {
    let (holder, chat) = open_stored();
    holder.fold_input(Input::Intent(Intent::SendPrompt("hola".to_owned())));
    (holder, chat)
}

/// THE KEY RISK (S3 x T1): the index changes INSIDE the open window, so the
/// fold that would have carried it is superseded by the trailing flush built
/// with `push_view` - whose gate omits an index the tracker says was sent.
/// The flush is built AT emit time from the state the holder holds then, so it
/// must still carry the mid-burst index: the web never ends without it.
#[test]
fn a_mid_window_index_change_still_reaches_the_web_through_the_trailing_flush() {
    let (holder, chat) = prepared();
    let recorder = Recorder::new(WIDE_WINDOW);
    let (source, runner) = spawned(&holder, &recorder);

    source.send(message_start(&chat)).expect("the pump listens");
    source.send(delta(&chat, "una ")).expect("the pump listens");
    // The transcript claim: the session's rows arrive as they really are, one
    // user message MORE than the index held - a rebuild, a new revision, a
    // slice that under the wide window is never built and is superseded.
    source
        .send(history(
            &chat,
            &[("user", "hola"), ("assistant", "ey"), ("user", "segundo")],
        ))
        .expect("the pump listens");
    drop(source);
    runner.join().expect("the pump ends with its source");

    let views = recorder.views_recorded();
    assert_eq!(
        views.len(),
        2,
        "the burst was coalesced to a leading edge and a trailing flush"
    );
    let held = last_index_carried(&views).expect("some push carried an index");
    assert_eq!(
        held.entries.len(),
        2,
        "the trailing flush carried the MID-BURST index, not a stale one"
    );
    assert_eq!(
        held.entries[1],
        UserIndexEntryView {
            id: "msg-2".to_owned(),
            first_line: "segundo".to_owned(),
            row: 2,
        }
    );
    // What the web ends with is exactly what a fresh read answers.
    assert_eq!(
        Some(&held),
        holder.view().user_index.as_ref(),
        "the held index after the burst is the fresh read's index"
    );
}

/// A lost push (the window closed between the build and the emit): the tracker
/// advanced at BUILD time, so the NEXT push must carry the index again instead
/// of leaving the web without one until the next index change or chat switch.
#[test]
fn a_failed_emit_is_repaired_by_the_next_push_carrying_the_index() {
    let (holder, chat) = prepared();
    let recorder = Recorder::failing_first(WIDE_WINDOW, true);
    let (source, runner) = spawned(&holder, &recorder);

    // The leading edge carries the index and FAILS to emit.
    source.send(message_start(&chat)).expect("the pump listens");
    source.send(delta(&chat, "una ")).expect("the pump listens");
    drop(source);
    runner.join().expect("the pump ends with its source");

    let views = recorder.views_recorded();
    assert_eq!(views.len(), 1, "the trailing flush was recorded");
    let repaired = views[0]
        .user_index
        .as_ref()
        .expect("the next push after a failed emit carries the index again");
    assert_eq!(repaired.entries.len(), 1, "the chat's own index");
    assert_eq!(repaired.entries[0].first_line, "hola");
    assert_eq!(repaired.rows, 2, "including the assistant row opened");
    assert_eq!(
        Some(repaired),
        holder.view().user_index.as_ref(),
        "what the web received is what a fresh read answers"
    );
}

/// Two chats cannot share an index revision (one counter bumps both), so the
/// tracker's `(chat, revision)` key is what keeps the two held indexes apart;
/// and a chat whose index is EMPTY is still carried on the switch.
#[test]
fn a_switch_to_an_empty_chat_and_back_carries_each_chats_own_index() {
    let (holder, first) = open_stored();
    holder.fold_input(Input::Intent(Intent::SendPrompt("hola".to_owned())));

    let other = ChatId::of_session("/sessions/b.jsonl");
    let to_other = holder.fold_input(Input::Intent(Intent::OpenChat(other.clone())));
    let index = to_other
        .user_index
        .expect("an empty chat still carries its (empty) index on the switch");
    assert!(
        index.entries.is_empty(),
        "the new chat's index is its own, never the chat just left"
    );

    let back = holder.fold_input(Input::Intent(Intent::OpenChat(first)));
    let index = back
        .user_index
        .expect("going back carries the first chat's index");
    assert_eq!(index.entries.len(), 1);
    assert_eq!(index.entries[0].first_line, "hola");
}

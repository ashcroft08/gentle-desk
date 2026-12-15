//! Independent verifier probes for T1 (odd/tasks/stream-perf.md, S1). They pin
//! the request's attack angles that the suite's own tests do not:
//!
//! - a SUB-FRAME turn (start and settle inside one window) still shows the web
//!   notification detector (`notifications/detect.ts`) its Working ->
//!   not-Working pair on two CONSECUTIVE pushed slices, and the burst still
//!   ends on the settled state after the last fold;
//! - a CONTINUOUS stream of deltas never starves the trailing flush: the
//!   deadline is enforced while events keep arriving, and the last push
//!   carries the final text;
//! - a randomized burst under the REAL 16 ms window never loses a fold and
//!   never emits an older slice after a newer one on the pump's own thread
//!   (the deadline-races-an-arriving-event interleavings included);
//! - immediate pushes interleaved with a pending window over repeated rounds,
//!   under the real window, are never followed by an older slice.
//!
//! Landed from the independent verifier (C:/Users/josep/dev/gentle-desk/target/
//! verifier-probes/stream_coalesce_probes.rs) with THREE adaptations, all
//! mechanical and none touching a rule or an assertion:
//!
//! - `#![allow(clippy::redundant_closure, clippy::unnecessary_cast)]` below, for
//!   two verifier-side lints, so `clippy -D warnings` stays clean;
//! - `spawned`'s return type and one `recorder.gate.immediate(&view)` call are
//!   reflowed by `cargo fmt` (they were not rustfmt-clean as they stood).

#![allow(clippy::redundant_closure, clippy::unnecessary_cast)]

mod pump_seam;

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gentle_app::{ChatId, Input, Intent};
use gentle_core::rpc::{AssistantMessageEvent, RpcEvent, RpcMessage};
use gentle_desk_lib::coalesce::{EmitGate, WINDOW};
use gentle_desk_lib::contract::{ChatActivityMark, ChatActivityView, ChatItemView, ViewState};
use gentle_desk_lib::events::pump_coalesced;
use gentle_runtime::chat_runtime::Converted;
use pump_seam::open_stored;

/// How long a wait for a push may take before the probe fails.
const WAIT_LIMIT: Duration = Duration::from_secs(15);

/// A recorder gate: every slice it shows is kept.
struct Recorder {
    gate: Arc<EmitGate>,
    shown: Arc<Mutex<Vec<ViewState>>>,
}

impl Recorder {
    fn new(window: Duration) -> Self {
        let gate = EmitGate::with_window(window);
        let shown = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&shown);
        gate.install(Arc::new(move |view: &ViewState| {
            record.lock().expect("shown mutex").push(view.clone());
            Ok(())
        }));
        Self { gate, shown }
    }

    fn views(&self) -> Vec<ViewState> {
        self.shown.lock().expect("shown mutex").clone()
    }

    fn count(&self) -> usize {
        self.shown.lock().expect("shown mutex").len()
    }

    fn wait_for(&self, count: usize) -> Vec<ViewState> {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let views = self.views();
            if views.len() >= count {
                return views;
            }
            assert!(
                Instant::now() < deadline,
                "only {} of the {count} expected pushes arrived",
                views.len()
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// Waits until the LAST recorded slice carries `expected` as its streamed
    /// text, and answers the recorded slices.
    fn wait_for_last_text(&self, expected: &str) -> Vec<ViewState> {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let views = self.views();
            let last = views
                .last()
                .map(|view| streamed_text(view))
                .unwrap_or_default();
            if last == expected {
                return views;
            }
            assert!(
                Instant::now() < deadline,
                "the last pushed slice never carried the final state: {last:?}"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// The text of the streamed answer in one slice.
fn streamed_text(view: &ViewState) -> String {
    view.items
        .iter()
        .rev()
        .find_map(|item| match item {
            ChatItemView::Message(message) => Some(message.text.clone()),
            ChatItemView::Thinking(_) | ChatItemView::Tool(_) => None,
        })
        .unwrap_or_default()
}

/// What the state holds for the streamed answer, read off the holder until it
/// carries `expected` or the wait runs out.
fn wait_for_holder_text(holder: &gentle_desk_lib::bridge::AppStateHolder, expected: &str) {
    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        if streamed_text(&holder.view()) == expected {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the pump never folded the burst: the state holds {:?}",
            streamed_text(&holder.view())
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn message_start_input(chat: &ChatId) -> Input {
    Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::MessageStart(RpcMessage {
            role: "assistant".to_owned(),
            raw: serde_json::json!({}),
        }),
    }
}

fn message_start(chat: &ChatId) -> Converted {
    Converted::Input(message_start_input(chat))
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

fn agent_start(chat: &ChatId) -> Converted {
    Converted::Input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentStart,
    })
}

fn agent_end(chat: &ChatId) -> Converted {
    Converted::Input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentEnd { will_retry: None },
    })
}

/// Spawns the coalesced pump over `holder` with `recorder`'s gate, and answers
/// the channel to feed it with.
fn spawned(
    holder: &Arc<gentle_desk_lib::bridge::AppStateHolder>,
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

/// A turn that starts and settles INSIDE one window: the notification detector
/// needs the Working mark and its clearing on two consecutive pushed slices,
/// and the burst must still end on the settled state.
#[test]
fn a_sub_frame_turn_shows_the_working_to_settled_pair_on_consecutive_pushes() {
    let (holder, chat) = open_stored();
    // A window far longer than the turn: every slice below can only come from a
    // leading edge or the S1 mark exception, never from the timer.
    let recorder = Recorder::new(Duration::from_secs(5));
    let (source, runner) = spawned(&holder, &recorder);

    for converted in [
        message_start(&chat),
        agent_start(&chat),
        delta(&chat, "t0 "),
        delta(&chat, "t1 "),
        agent_end(&chat),
    ] {
        source.send(converted).expect("the pump is listening");
    }

    // Push 1: the leading edge (the message open, no text, no mark yet).
    // Push 2: the mark exception - the working mark, shown at once.
    // Push 3: the mark exception again - the cleared mark, with the deltas
    //         folded so far. Pushes 2 and 3 are CONSECUTIVE, so the detector
    //         sees the transition nothing else could have shown it.
    // Push 4: the trailing flush of the open window (the deltas made it owed).
    let shown = recorder.wait_for(4);
    assert!(
        streamed_text(&shown[0]).is_empty() && shown[0].activity.is_empty(),
        "the leading edge is the state after the first fold"
    );
    assert_eq!(
        shown[1].activity,
        vec![ChatActivityView {
            chat_id: chat.as_str().to_owned(),
            activity: ChatActivityMark::Working,
        }],
        "the working mark reaches a pushed slice inside the window"
    );
    assert!(
        shown[2].activity.is_empty(),
        "the cleared mark reaches the next pushed slice: the detector's pair"
    );
    assert_eq!(
        streamed_text(&shown[2]),
        "t0 t1 ",
        "the settled slice carries every fold of the turn"
    );
    // The burst ends on the settled state.
    assert_eq!(
        streamed_text(&shown[3]),
        "t0 t1 ",
        "the trailing flush carries the final state"
    );
    assert_eq!(shown[3], holder.push_view(), "the flush is the state held");
    std::thread::sleep(Duration::from_secs(5));
    assert_eq!(recorder.count(), 4, "nothing else is pushed for that turn");

    drop(source);
    runner.join().expect("the pump ends when its source closes");
}

/// A delta every 2 ms for nearly a second, against the REAL 16 ms window: the
/// deadline must fire between events, so pushes appear WHILE the stream is
/// still running, and the last push carries the final text.
#[test]
fn a_continuous_stream_never_starves_the_trailing_flush() {
    let (holder, chat) = open_stored();
    holder.fold_input(message_start_input(&chat));
    let recorder = Recorder::new(WINDOW);
    let (source, runner) = spawned(&holder, &recorder);

    let total = 400;
    let final_text: String = (0..total).map(|i| format!("w{i} ")).collect();
    let (done_tx, done_rx) = channel();
    let sender = {
        let chat = chat.clone();
        let feed = source.clone();
        std::thread::spawn(move || {
            for i in 0..total {
                feed.send(delta(&chat, &format!("w{i} ")))
                    .expect("the pump is listening");
                std::thread::sleep(Duration::from_millis(2));
            }
            let _ = done_tx.send(());
        })
    };

    // The stream is still running here: two windows must already have flushed.
    // A Timeout is the expected answer - the sender needs ~800 ms.
    let _ = done_rx.recv_timeout(Duration::from_millis(300));
    let mid_stream = recorder.count();
    assert!(
        mid_stream >= 2,
        "the trailing flush starved while deltas kept arriving: {mid_stream} pushes in 300 ms"
    );

    // Let the stream end and the last window flush.
    done_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the sender ended");
    sender.join().expect("the sender never panics");
    wait_for_holder_text(&holder, &final_text);
    let shown = recorder.wait_for_last_text(&final_text);
    assert_eq!(
        streamed_text(shown.last().expect("at least one push happened")),
        final_text,
        "the last push of the stream carries the final state"
    );

    drop(source);
    runner.join().expect("the pump ends when its source closes");
}

/// A pseudo-random burst under the REAL 16 ms window (gaps 0..20 ms straddle
/// the deadline): whatever the interleaving of the deadline with an arriving
/// event, no fold is lost, no older slice follows a newer one on the pump's
/// own thread, and the last push is the final state.
#[test]
fn a_randomized_burst_under_the_real_window_never_loses_or_reorders_text() {
    let (holder, chat) = open_stored();
    holder.fold_input(message_start_input(&chat));
    let recorder = Recorder::new(WINDOW);
    let (source, runner) = spawned(&holder, &recorder);

    let total = 120;
    let final_text: String = (0..total).map(|i| format!("r{i} ")).collect();
    let mut rng = 0x2545_F491_4F6C_DD1D_u64;
    for i in 0..total {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let gap = (rng % 20) as u64;
        std::thread::sleep(Duration::from_millis(gap));
        source
            .send(delta(&chat, &format!("r{i} ")))
            .expect("the pump is listening");
    }
    drop(source);
    runner.join().expect("the pump ends when its source closes");

    wait_for_holder_text(&holder, &final_text);
    let shown = recorder.views();
    assert!(
        !shown.is_empty(),
        "the burst pushed at least its leading slice"
    );
    // The text of one streamed message only grows, and the pump is the one
    // folder: every pushed slice is a prefix of the final text, the prefixes
    // never shrink (no older state after a newer one), and the last slice is
    // the final state.
    let mut last_len = 0_usize;
    for (index, view) in shown.iter().enumerate() {
        let text = streamed_text(view);
        assert!(
            final_text.starts_with(&text),
            "slice {index} carries text the final state does not hold: {text:?}"
        );
        assert!(
            text.len() >= last_len,
            "slice {index} went back to an older state: {text:?} after {last_len} chars"
        );
        last_len = text.len();
    }
    assert_eq!(
        streamed_text(shown.last().expect("at least one push happened")),
        final_text,
        "the last pushed slice is the final state of the burst"
    );
}

/// Immediate pushes interleaved with a pending window over repeated rounds,
/// under the REAL 16 ms window: once an immediate push has named a chat, no
/// later slice names a chat the script had already left (no older state after
/// a newer immediate push, whichever way the deadline and the flush land).
///
/// RED today, ~2 runs in 10: `EmitGate::show` (`src/coalesce.rs`) clones the
/// sink and emits outside any lock, so a pump slice built from an older state
/// can be recorded after a newer immediate push. GREEN once `show` builds the
/// slice while holding the sink mutex.
#[test]
fn immediate_pushes_between_pending_folds_are_never_followed_by_older_slices() {
    let (holder, chat) = open_stored();
    holder.fold_input(message_start_input(&chat));
    let recorder = Recorder::new(WINDOW);
    let (source, runner) = spawned(&holder, &recorder);

    let x = ChatId::of_session("/sessions/x.jsonl");
    let y = ChatId::of_session("/sessions/y.jsonl");
    let script = [
        chat.clone(),
        x.clone(),
        y.clone(),
        x.clone(),
        y.clone(),
        x.clone(),
        y.clone(),
        x.clone(),
    ];
    let mut seen = 0_usize;

    for round in 0..7 {
        // A delta: a leading edge the first time, a pending fold after.
        source
            .send(delta(&chat, &format!("o{round} ")))
            .expect("the pump is listening");
        // The intent path folds and pushes at once, while the pump's window may
        // hold the delta pending.
        let target = script[round + 1].clone();
        holder.fold_input(Input::Intent(Intent::OpenChat(target.clone())));
        let view = holder.fold_input(Input::ChatOpened {
            chat: target.clone(),
        });
        assert_eq!(view.foreground_chat.as_deref(), Some(target.as_str()));
        recorder
            .gate
            .immediate(&view)
            .expect("the push is recorded");

        // The window of this round has flushed by the time the walk runs; the
        // immediate slice itself is recorded above, so the walk sees both.
        std::thread::sleep(WINDOW * 4);

        // This round's NEW slices may name the PREVIOUS foreground (a slice
        // recorded around the immediate push) and this round's target, in that
        // order - never a chat the script had already left, and never the
        // previous one after this round's target.
        let views = recorder.views();
        let fresh = &views[views.len().min(seen)..];
        seen = views.len();
        let previous = script[round].as_str().to_owned();
        let target_name = target.as_str().to_owned();
        let mut at_previous = true;
        for (index, view) in fresh.iter().enumerate() {
            let named = view.foreground_chat.as_deref().unwrap_or("").to_owned();
            if named == previous && at_previous {
                continue;
            }
            if named == target_name {
                at_previous = false;
                continue;
            }
            panic!(
                "a slice older than the immediate push was emitted: foreground {named:?} at slice {index} of round {round}, expecting {previous:?} or {target_name:?}"
            );
        }
    }

    drop(source);
    runner.join().expect("the pump ends when its source closes");
}

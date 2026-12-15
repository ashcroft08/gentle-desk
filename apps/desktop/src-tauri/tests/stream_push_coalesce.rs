//! The coalesced push of the child-event pump: T1 of odd/tasks/stream-perf.md
//! (S1).
//!
//! What is pinned here, with no child and no window anywhere:
//!
//! - a burst folded inside one window emits the leading slice and ONE trailing
//!   slice, and the trailing one is the final folded state;
//! - an isolated change is emitted at once (leading edge), never after a window;
//! - changes spaced wider than the window each emit;
//! - an immediate (intent) push interleaved with a pending coalesced slot is
//!   never followed by an OLDER slice;
//! - the final state of a burst equals what the uncoalesced path shows
//!   (differential);
//! - closing the source with a pending slot ends the pump thread at once,
//!   flushing the newest state instead of waiting for the window;
//! - the raw pump seam the existing suites drive still pushes one slice per
//!   event.

mod pump_seam;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gentle_app::{ChatId, Input, Intent};
use gentle_core::rpc::{AssistantMessageEvent, RpcEvent, RpcMessage};
use gentle_desk_lib::coalesce::{EmitGate, WINDOW};
use gentle_desk_lib::contract::{ChatActivityMark, ChatActivityView, ChatItemView, ViewState};
use gentle_desk_lib::events::{pump, pump_coalesced, spawn_coalesced_pump, Push};
use gentle_runtime::chat_runtime::Converted;
use pump_seam::open_stored;

/// How long a wait for a push may take before the test fails: a push that is due
/// arrives in microseconds, so this only bounds a broken run.
const WAIT_LIMIT: Duration = Duration::from_secs(15);

/// A window wide enough that a scripted burst's folds all land inside it whatever
/// this machine is doing, so what a test COUNTS never depends on how fast it
/// folds. The app's own window is [`WINDOW`] (16 ms), pinned on its own below and
/// used as it stands where the script spaces its events.
const WIDE: Duration = Duration::from_secs(1);

/// A gate whose emit records every slice it shows, with the moment it landed.
struct Recorder {
    gate: Arc<EmitGate>,
    shown: Arc<Mutex<Vec<(Instant, ViewState)>>>,
}

impl Recorder {
    fn new(window: Duration) -> Self {
        let gate = EmitGate::with_window(window);
        let shown = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&shown);
        gate.install(Arc::new(move |view: &ViewState| {
            record
                .lock()
                .expect("shown mutex")
                .push((Instant::now(), view.clone()));
            Ok(())
        }));
        Self { gate, shown }
    }

    fn views(&self) -> Vec<ViewState> {
        self.shown
            .lock()
            .expect("shown mutex")
            .iter()
            .map(|(_, view)| view.clone())
            .collect()
    }

    fn count(&self) -> usize {
        self.shown.lock().expect("shown mutex").len()
    }

    /// Waits for at least `count` pushes to be recorded, and answers the slices
    /// recorded so far.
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

/// The message open of one assistant turn, as the reducer folds it.
fn message_start_input(chat: &ChatId) -> Input {
    Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::MessageStart(RpcMessage {
            role: "assistant".to_owned(),
            raw: serde_json::json!({}),
        }),
    }
}

/// The same message open, as the pump receives it from the translator.
fn message_start(chat: &ChatId) -> Converted {
    Converted::Input(message_start_input(chat))
}

/// A burst of `deltas` streamed chunks inside one assistant message: one open
/// plus one text delta each, exactly what a child reports for a reply.
fn burst(chat: &ChatId, deltas: usize) -> Vec<Converted> {
    let mut events = vec![message_start(chat)];
    events.extend((0..deltas).map(|i| delta(chat, &format!("t{i} "))));
    events
}

/// One streamed text chunk of that chat's child.
fn delta(chat: &ChatId, text: &str) -> Converted {
    Converted::Input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::MessageUpdate(AssistantMessageEvent::TextDelta {
            content_index: 0,
            delta: text.to_owned(),
        }),
    })
}

/// The text the whole burst spells.
fn burst_text(deltas: usize) -> String {
    (0..deltas).map(|i| format!("t{i} ")).collect()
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

#[test]
fn the_window_is_one_frame() {
    assert_eq!(
        WINDOW,
        Duration::from_millis(16),
        "S1's window is one frame of a 60 Hz display"
    );
}

#[test]
fn a_burst_inside_one_window_emits_the_leading_and_the_trailing_slice_only() {
    let (holder, chat) = open_stored();
    let recorder = Recorder::new(WIDE);
    let (source, receiver) = channel();
    let runner = {
        let holder = Arc::clone(&holder);
        let gate = Arc::clone(&recorder.gate);
        std::thread::spawn(move || pump_coalesced(receiver, &holder, None, gate))
    };

    for converted in burst(&chat, 5) {
        source.send(converted).expect("the pump is listening");
    }
    // The leading edge is shown while the window is still open: it is the state
    // after the FIRST fold (the message open, which carries no text yet), not the
    // burst's end.
    let leading = recorder.wait_for(1);
    assert_eq!(
        streamed_text(&leading[0]),
        "",
        "the leading slice is the state after the FIRST fold, not the burst's end"
    );
    // The window closes and the newest folded state arrives as the trailing slice.
    let shown = recorder.wait_for(2);
    assert_eq!(
        streamed_text(&shown[1]),
        burst_text(5),
        "the trailing slice carries the final folded state of the burst"
    );
    assert_eq!(
        shown[1],
        holder.push_view(),
        "the trailing slice is the state the holder holds"
    );
    // Nothing else is pushed for that window.
    std::thread::sleep(WIDE + Duration::from_millis(300));
    assert_eq!(
        recorder.count(),
        2,
        "exactly the leading and trailing slices"
    );
    drop(source);
    runner.join().expect("the pump ends when its source closes");
}

#[test]
fn an_isolated_change_is_shown_at_once() {
    let (holder, chat) = open_stored();
    // The message is opened outside the pump so the pump receives ONE event;
    // the window is long so "at once" cannot be confused with "at the flush".
    holder.fold_input(message_start_input(&chat));
    let recorder = Recorder::new(WIDE);
    let (source, receiver) = channel();
    let runner = {
        let holder = Arc::clone(&holder);
        let gate = Arc::clone(&recorder.gate);
        std::thread::spawn(move || pump_coalesced(receiver, &holder, None, gate))
    };

    let sent = Instant::now();
    source
        .send(delta(&chat, "solo"))
        .expect("the pump is listening");
    let shown = recorder.wait_for(1);
    let waited = sent.elapsed();
    assert_eq!(streamed_text(&shown[0]), "solo");
    assert!(
        waited < WIDE / 2,
        "the first change of an idle period waited {waited:?} on a {WIDE:?} window"
    );
    // The window closes with nothing pending: no second slice.
    std::thread::sleep(WIDE + Duration::from_millis(300));
    assert_eq!(recorder.count(), 1, "an isolated change is emitted once");
    drop(source);
    runner.join().expect("the pump ends when its source closes");
}

#[test]
fn changes_spaced_wider_than_the_window_each_emit() {
    let (holder, chat) = open_stored();
    holder.fold_input(message_start_input(&chat));
    // The shipping window, with the script spacing its events wider than it.
    let recorder = Recorder::new(WINDOW);
    let (source, receiver) = channel();
    let runner = {
        let holder = Arc::clone(&holder);
        let gate = Arc::clone(&recorder.gate);
        std::thread::spawn(move || pump_coalesced(receiver, &holder, None, gate))
    };

    for (index, text) in ["a", "b", "c"].into_iter().enumerate() {
        source
            .send(delta(&chat, text))
            .expect("the pump is listening");
        let shown = recorder.wait_for(index + 1);
        let expected: String = ["a", "b", "c"][..=index].concat();
        assert_eq!(
            streamed_text(&shown[index]),
            expected,
            "event {index} is shown on its own leading edge"
        );
        std::thread::sleep(WINDOW * 4);
    }
    assert_eq!(recorder.count(), 3, "one slice per event, none coalesced");
    drop(source);
    runner.join().expect("the pump ends when its source closes");
}

#[test]
fn an_immediate_push_is_never_followed_by_an_older_coalesced_slice() {
    let (holder, chat) = open_stored();
    // Long enough to fold a burst and push an intent while the slot is pending.
    let recorder = Recorder::new(WIDE);
    let (source, receiver) = channel();
    let runner = {
        let holder = Arc::clone(&holder);
        let gate = Arc::clone(&recorder.gate);
        std::thread::spawn(move || pump_coalesced(receiver, &holder, None, gate))
    };

    // A burst whose LAST fold sits in the pending slot of the open window.
    for converted in burst(&chat, 2) {
        source.send(converted).expect("the pump is listening");
    }
    wait_for_holder_text(&holder, &burst_text(2));
    assert_eq!(
        recorder.count(),
        1,
        "only the leading slice was shown so far"
    );

    // An intent path folds and pushes at once, while the slot is still pending:
    // the state now names another foreground chat.
    let other = ChatId::of_session("/sessions/other.jsonl");
    holder.fold_input(Input::Intent(Intent::OpenChat(other.clone())));
    let view = holder.fold_input(Input::ChatOpened {
        chat: other.clone(),
    });
    assert_eq!(view.foreground_chat.as_deref(), Some(other.as_str()));
    recorder
        .gate
        .immediate(&view)
        .expect("the immediate push is recorded");
    let shown = recorder.wait_for(2);
    assert_eq!(shown[1].foreground_chat.as_deref(), Some(other.as_str()));

    // The window closes: whatever it still flushes can never be the older state
    // of the pending slot (whose foreground chat was `chat`).
    std::thread::sleep(WIDE + Duration::from_millis(300));
    for after in recorder.views().iter().skip(2) {
        assert_eq!(
            after.foreground_chat.as_deref(),
            Some(other.as_str()),
            "a slice older than the immediate push was emitted after it"
        );
    }
    drop(source);
    runner.join().expect("the pump ends when its source closes");
}

#[test]
fn an_older_pump_slice_is_never_emitted_after_a_newer_immediate_one() {
    let (holder, _chat) = open_stored();
    let old_slice = holder.view();
    let other = ChatId::of_session("/sessions/other.jsonl");
    holder.fold_input(Input::Intent(Intent::OpenChat(other.clone())));
    let new_slice = holder.fold_input(Input::ChatOpened {
        chat: other.clone(),
    });
    assert_ne!(
        old_slice.foreground_chat, new_slice.foreground_chat,
        "the two slices are told apart by the foreground chat"
    );

    // The sink: the FIRST slice it is handed signals and then blocks until this
    // test releases it. That is a wide, deterministic window for a second
    // emitter to overtake the first one - which the serialized emit must never
    // allow, whatever order the two threads reach the gate in.
    let gate = EmitGate::with_window(WIDE);
    let (recorded_tx, recorded_rx) = channel::<Option<String>>();
    let (started_tx, started_rx) = channel::<()>();
    let (release_tx, release_rx) = channel::<()>();
    let release_rx = Mutex::new(release_rx);
    let first = AtomicBool::new(true);
    gate.install(Arc::new(move |view: &ViewState| {
        let label = view.foreground_chat.clone();
        if first.swap(false, Ordering::SeqCst) {
            let _ = started_tx.send(());
            let _ = release_rx.lock().expect("release mutex").recv();
        }
        let _ = recorded_tx.send(label);
        Ok(())
    }));

    // The pump's side: a leading edge whose slice is built from the OLDER state.
    let pump_gate = Arc::clone(&gate);
    let pump = {
        let old = old_slice.clone();
        std::thread::spawn(move || {
            let _ = pump_gate.after_fold(|| old);
        })
    };
    started_rx
        .recv_timeout(WAIT_LIMIT)
        .expect("the pump's slice reached the sink and blocked there");

    // The intent's side, while the pump's emit is in flight: this slice is the
    // NEWER state and must be emitted AFTER the pump's, never before it.
    let immediate = {
        let new = new_slice.clone();
        let g = Arc::clone(&gate);
        std::thread::spawn(move || {
            let _ = g.immediate(&new);
        })
    };
    // Let the immediate emitter reach the gate while the first emit is held.
    std::thread::sleep(Duration::from_millis(100));
    release_tx.send(()).expect("the sink is still held");

    pump.join().expect("the pump thread never panics");
    immediate.join().expect("the immediate thread never panics");

    let emitted: Vec<Option<String>> = recorded_rx.try_iter().collect();
    assert_eq!(
        emitted,
        vec![
            old_slice.foreground_chat.clone(),
            new_slice.foreground_chat.clone()
        ],
        "the older pump slice must be emitted BEFORE the newer immediate one"
    );
}

#[test]
fn a_fold_that_moves_a_chat_activity_mark_is_pushed_at_once() {
    let (holder, chat) = open_stored();
    // A window far longer than this test: nothing inside it is flushed by the
    // timer while the test runs, so a mark's slice can only come from the S1
    // exception - the fold that moves a chat's activity mark shows at once.
    let recorder = Recorder::new(Duration::from_secs(5));
    let (source, receiver) = channel();
    let runner = {
        let holder = Arc::clone(&holder);
        let gate = Arc::clone(&recorder.gate);
        std::thread::spawn(move || pump_coalesced(receiver, &holder, None, gate))
    };

    // The message opens: the leading edge, which opens the window.
    source
        .send(message_start(&chat))
        .expect("the pump is listening");
    recorder.wait_for(1);
    assert_eq!(recorder.count(), 1);

    // The child starts working INSIDE the open window: the mark reaches a pushed
    // slice now, not at the window's end, where a fast turn would already have
    // cleared it and the notifications' detector (`notifications/detect.ts`,
    // consecutive pushed slices) would miss the reply it announces.
    let sent = Instant::now();
    source
        .send(Converted::Input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentStart,
        }))
        .expect("the pump is listening");
    let shown = recorder.wait_for(2);
    let waited = sent.elapsed();
    let working = ChatActivityView {
        chat_id: chat.as_str().to_owned(),
        activity: ChatActivityMark::Working,
    };
    assert_eq!(
        shown[1].activity,
        vec![working],
        "the slice pushed at once carries the working mark"
    );
    assert!(
        waited < Duration::from_secs(1),
        "the mark waited {waited:?} on a 5 s window"
    );

    // An ordinary fold inside the same open window still waits for the trailing
    // flush.
    source
        .send(delta(&chat, "t0 "))
        .expect("the pump is listening");
    assert_eq!(
        recorder.count(),
        2,
        "a streamed delta inside the window does not push"
    );

    // The turn ends: clearing the mark is a mark move too, shown at once.
    source
        .send(Converted::Input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentEnd { will_retry: None },
        }))
        .expect("the pump is listening");
    let ended = recorder.wait_for(3);
    assert_eq!(
        ended[2].activity,
        Vec::new(),
        "the cleared mark is pushed at once, with the delta folded so far"
    );
    assert_eq!(
        streamed_text(&ended[2]),
        "t0 ",
        "the slice carries the state after its own fold"
    );

    drop(source);
    runner.join().expect("the pump ends when its source closes");
}

#[test]
fn the_coalesced_burst_ends_on_the_state_the_uncoalesced_path_shows() {
    let (raw_holder, raw_chat) = open_stored();
    let (coalesced_holder, coalesced_chat) = open_stored();
    assert_eq!(raw_chat, coalesced_chat);
    let script = burst(&raw_chat, 12);

    // The uncoalesced path: one push per event, the seam the app ran before S1.
    let raw = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&raw);
    let push: Push = Box::new(move |view| {
        recorded.lock().expect("raw mutex").push(view);
    });
    let (source, receiver) = channel();
    for converted in script.clone() {
        source.send(converted).expect("the channel is open");
    }
    drop(source);
    pump(receiver, &raw_holder, None, push);
    let raw = raw.lock().expect("raw mutex").clone();
    assert_eq!(raw.len(), 13, "one slice per event on the raw seam");

    // The coalesced path: the same script through the same fold and the same
    // slice derivation, with the emit coalesced.
    let recorder = Recorder::new(WIDE);
    let (source, receiver) = channel();
    for converted in script {
        source.send(converted).expect("the channel is open");
    }
    drop(source);
    pump_coalesced(
        receiver,
        &coalesced_holder,
        None,
        Arc::clone(&recorder.gate),
    );
    let shown = recorder.views();
    assert!(
        shown.len() < raw.len(),
        "the coalesced path pushed {} slices against the raw {}",
        shown.len(),
        raw.len()
    );
    assert_eq!(
        shown.last().expect("the burst pushed its final slice"),
        raw.last().expect("the raw path pushed its last slice"),
        "the final state of a burst does not depend on the coalescing"
    );
    assert_eq!(
        *shown.last().expect("the burst pushed its final slice"),
        coalesced_holder.push_view(),
        "the trailing slice is the state the holder holds"
    );
}

#[test]
fn shutdown_with_a_pending_slot_flushes_and_ends_the_thread() {
    let (holder, chat) = open_stored();
    // A window far longer than the test: the flush on shutdown is what ends the
    // wait, never the timer.
    let recorder = Recorder::new(Duration::from_secs(60));
    let (source, receiver) = channel();
    let gate = Arc::clone(&recorder.gate);
    let holder_in_thread = Arc::clone(&holder);
    let runner = spawn_coalesced_pump(receiver, holder_in_thread, None, gate)
        .expect("the coalesced pump thread starts");

    for converted in burst(&chat, 2) {
        source.send(converted).expect("the pump is listening");
    }
    wait_for_holder_text(&holder, &burst_text(2));
    assert_eq!(recorder.count(), 1, "the burst's last folds are pending");

    let closing = Instant::now();
    drop(source);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !runner.is_finished() {
        assert!(
            Instant::now() < deadline,
            "the pump thread outlived its closed source waiting for a 60 s window"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    runner.join().expect("the pump thread never panics");
    assert!(
        closing.elapsed() < Duration::from_secs(5),
        "shutdown did not wait for the window"
    );
    let shown = recorder.views();
    assert_eq!(
        shown.len(),
        2,
        "the leading slice and the flush on shutdown"
    );
    assert_eq!(
        streamed_text(&shown[1]),
        burst_text(2),
        "shutdown flushed the pending state before the thread ended"
    );
}

#[test]
fn the_raw_pump_seam_still_pushes_one_slice_per_event() {
    let (holder, chat) = open_stored();
    let pushed = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&pushed);
    let push: Push = Box::new(move |view: ViewState| {
        recorded.lock().expect("pushed mutex").push(view);
    });
    let (source, receiver) = channel();
    for converted in burst(&chat, 3) {
        source.send(converted).expect("the channel is open");
    }
    drop(source);
    pump(receiver, &holder, None, push);
    let pushed = pushed.lock().expect("pushed mutex").clone();
    assert_eq!(
        pushed.len(),
        4,
        "the uncoalesced seam the existing suites drive pushes every fold"
    );
    assert_eq!(
        streamed_text(pushed.last().expect("the last fold is pushed")),
        burst_text(3)
    );
}

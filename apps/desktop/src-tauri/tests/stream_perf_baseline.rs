//! The baseline measurement of the streamed push: T0 of odd/tasks/stream-perf.md
//! (S5), the numbers the whole feature is judged against.
//!
//! What is measured, per scenario, on a SCRIPTED streaming chat with no model and
//! no child anywhere:
//!
//! - pushes per second and pushes per event, over one streamed assistant turn
//!   fed through the REAL push path: the pump the app runs on its own thread
//!   (`events::pump_coalesced` since T1, `events::pump` before it - the same
//!   `fold_event` behind both), the same `AppStateHolder::fold_event`, the same
//!   `view_state` (the slice is derived per push, so `bytes/push` is what one
//!   push costs);
//! - bytes per push: the SERIALIZED `ViewState`, which is exactly the payload the
//!   running app hands `StateChanged` (`commands::emit_state` serializes it), so
//!   the number is the wire size and not an estimate;
//! - the user index's share of those bytes, and how many pushes carried it;
//! - the rows re-derived per push (both lists), which is the cost S3 and S4
//!   attack.
//!
//! Two sizes of session: 50 user turns and 400. The deltas are the same in both,
//! so the difference between the two lines is the cost of a long session's index
//! and history, not of a longer answer.
//!
//! This test NEVER fails on a number - it is a measurement, and the numbers are
//! recorded in the feature document's Log. What it pins is that it RAN (there are
//! pushes, and they carry bytes) and that the state a burst ends on survives:
//! the last push of the streamed turn carries the whole answer. Both hold before
//! and after the coalescing of S1, which is what lets the same harness print the
//! after-numbers in T5.

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use gentle_app::{ChatId, Input, Intent};
use gentle_core::rpc::{AssistantMessageEvent, RpcEvent, RpcMessage, RpcResponse};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::coalesce::EmitGate;
use gentle_desk_lib::contract::{ChatItemView, ViewState};
use gentle_desk_lib::events::pump_coalesced;
use gentle_runtime::chat_runtime::Converted;

/// The chat the scripted session lives in: a stored one, so nothing is rekeyed
/// and the pump has nothing to move.
const SESSION: &str = "/sessions/stream-perf.jsonl";

/// One short answer's worth of streamed text: a real provider's chunks are a few
/// characters each, and a 300-chunk answer is a 2 KB reply.
const DELTAS: usize = 300;

/// The two sessions measured: a short chat and a long one (the sizes T0 names).
const SHORT_TURNS: usize = 50;
const LONG_TURNS: usize = 400;

/// What one push cost, in the shape the document's table reads.
#[derive(Debug, Clone, Copy)]
struct PushSize {
    /// The serialized `ViewState`: the bytes of one `state-changed` event.
    total: usize,
    /// The duplicated text rows, and the transcript rows that carry them.
    messages: usize,
    items: usize,
    /// The user index alone, and how many entries it carried.
    user_index: usize,
    index_entries: usize,
    /// How many rows each list carried: the derivation a push pays for.
    item_rows: usize,
    message_rows: usize,
}

impl PushSize {
    /// The cost of ONE push, measured the way the app pays it: the whole slice
    /// is serialized per push, so serializing it here is part of the interval
    /// the rate is computed over.
    fn of(view: &ViewState) -> Self {
        Self {
            total: size_of(&view),
            messages: size_of(&view.messages),
            items: size_of(&view.items),
            user_index: view.user_index.as_ref().map_or(0, size_of),
            index_entries: view
                .user_index
                .as_ref()
                .map_or(0, |index| index.entries.len()),
            item_rows: view.items.len(),
            message_rows: view.messages.len(),
        }
    }
}

/// The serialized size of one value, `0` when it cannot be serialized (a value
/// that could not travel is never pushed, so this cannot fail on a real slice).
fn size_of<T: serde::Serialize>(value: &T) -> usize {
    serde_json::to_vec(value).map_or(0, |bytes| bytes.len())
}

/// One scenario's numbers.
struct Measured {
    turns: usize,
    pushes: usize,
    seconds: f64,
    sizes: Vec<PushSize>,
}

impl Measured {
    fn mean_total(&self) -> f64 {
        mean(self.sizes.iter().map(|size| size.total))
    }

    fn max_total(&self) -> usize {
        self.sizes.iter().map(|size| size.total).max().unwrap_or(0)
    }

    fn total_bytes(&self) -> usize {
        self.sizes.iter().map(|size| size.total).sum()
    }

    /// The pushes that carried a user index, and their mean size: a push whose
    /// index is absent (no foreground chat, or an empty one) must not be counted
    /// as "an index of zero bytes".
    fn index_pushes(&self) -> Vec<&PushSize> {
        self.sizes
            .iter()
            .filter(|size| size.index_entries > 0)
            .collect()
    }

    fn print(&self) {
        let pushes_per_s = self.pushes as f64 / self.seconds;
        let pushes_per_event = self.pushes as f64 / (DELTAS + 2) as f64;
        let index = self.index_pushes();
        let index_bytes = mean(index.iter().map(|size| size.user_index));
        let index_share = if self.mean_total() > 0.0 {
            index_bytes / self.mean_total() * 100.0
        } else {
            0.0
        };
        let entries = mean(self.sizes.iter().map(|size| size.index_entries));
        println!("== stream-perf baseline: {} user turns ==", self.turns);
        println!(
            "   script: 1 streamed assistant turn, {DELTAS} text deltas, {} queued events",
            DELTAS + 2
        );
        println!(
            "   pushes: {} over {:.4} s -> {:.1} pushes/s, {:.3} pushes per event",
            self.pushes, self.seconds, pushes_per_s, pushes_per_event
        );
        println!(
            "   bytes/push: mean {:.0}, max {}, total {}",
            self.mean_total(),
            self.max_total(),
            self.total_bytes()
        );
        println!(
            "   user index: {:.0} entries, {:.0} bytes/push, {:.1}% of the push, on {}/{} pushes",
            entries,
            index_bytes,
            index_share,
            index.len(),
            self.pushes
        );
        println!(
            "   rows derived per push: {:.0} items + {:.0} messages ({:.0} + {:.0} bytes; a text row travels in BOTH lists)",
            mean(self.sizes.iter().map(|size| size.item_rows)),
            mean(self.sizes.iter().map(|size| size.message_rows)),
            mean(self.sizes.iter().map(|size| size.items)),
            mean(self.sizes.iter().map(|size| size.messages)),
        );
        println!();
    }
}

/// The mean of a list, `0` when it is empty.
fn mean(values: impl Iterator<Item = usize>) -> f64 {
    let (sum, count) = values.fold((0usize, 0usize), |(sum, count), value| {
        (sum + value, count + 1)
    });
    if count == 0 {
        return 0.0;
    }
    sum as f64 / count as f64
}

/// One user turn and its answer, as a `get_messages` entry each: the history a
/// reopened session's child sends, which is the ONLY history the reducer takes.
fn history(turns: usize) -> serde_json::Value {
    let messages: Vec<serde_json::Value> = (0..turns)
        .flat_map(|turn| {
            [
                serde_json::json!({
                    "role": "user",
                    "content": format!("turn {turn}: how does the streamed push behave on a long session?"),
                }),
                serde_json::json!({
                    "role": "assistant",
                    "content": format!("turn {turn}: the slice is rebuilt per event, so a long session pays for its index on every delta."),
                }),
            ]
        })
        .collect();
    serde_json::json!({ "messages": messages })
}

/// The events of one scripted streaming turn: the message opens, `DELTAS` chunks
/// arrive, the turn closes. This is the burst the whole feature is about.
fn scripted_turn(chat: &ChatId) -> Vec<Converted> {
    let message = || RpcMessage {
        role: "assistant".to_owned(),
        raw: serde_json::json!({}),
    };
    let mut events = vec![Converted::Input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::MessageStart(message()),
    })];
    for chunk in 0..DELTAS {
        events.push(Converted::Input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::MessageUpdate(AssistantMessageEvent::TextDelta {
                content_index: 0,
                delta: format!("tok{chunk:03} "),
            }),
        }));
    }
    events.push(Converted::Input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::MessageEnd(RpcMessage {
            role: "assistant".to_owned(),
            raw: serde_json::json!({ "stopReason": "stop" }),
        }),
    }));
    events
}

/// What a scripted turn's whole text is, in one piece.
fn scripted_text() -> String {
    (0..DELTAS).map(|chunk| format!("tok{chunk:03} ")).collect()
}

/// One scenario: a stored chat with `turns` user turns of history, then the
/// scripted turn driven through the pump with a recording emit step.
fn measure(turns: usize) -> Measured {
    let holder = Arc::new(AppStateHolder::default());
    let chat = ChatId::of_session(SESSION);
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    // The history is SEEDED, not measured: it is the session the streamed turn
    // runs in, and folding it through `fold_input` pushes nothing.
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::Response(RpcResponse {
            id: None,
            command: "get_messages".to_owned(),
            outcome: Ok(history(turns)),
        }),
    });

    // The whole burst is queued before the pump runs, so the interval covers the
    // pump's own work (fold + derive + serialize) and no test-side pacing.
    let (source, receiver) = channel();
    for converted in scripted_turn(&chat) {
        source.send(converted).expect("the channel is open");
    }
    drop(source);

    let sizes = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&sizes);
    // The app's own coalesced path (stream-perf S1): the pump folds every event
    // and the gate shows the leading slice of each window and its newest state.
    let gate = EmitGate::new();
    gate.install(Arc::new(move |view: &ViewState| {
        recorded
            .lock()
            .expect("the size record")
            .push(PushSize::of(view));
        Ok(())
    }));

    let started = Instant::now();
    pump_coalesced(receiver, &holder, None, gate);
    let seconds = started.elapsed().as_secs_f64();

    let sizes = Arc::try_unwrap(sizes)
        .expect("the pump ended, so it holds no record")
        .into_inner()
        .expect("the size record");

    // The state a burst ends on survives it: the same assertion the after-numbers
    // of T5 must still satisfy once the pushes are coalesced.
    let held = holder.view();
    let last_text = held
        .items
        .iter()
        .rev()
        .find_map(|item| match item {
            ChatItemView::Message(message) => Some(message.text.clone()),
            ChatItemView::Thinking(_) | ChatItemView::Tool(_) => None,
        })
        .expect("the streamed answer is in the slice");
    assert_eq!(
        last_text,
        scripted_text(),
        "the final state of the burst is what the state holds"
    );
    // The id of the streamed message proves the WHOLE history was seeded: the
    // counter resumes after `msg-<n>` of the last history row (two rows per turn).
    let last_id = held
        .items
        .iter()
        .rev()
        .find_map(|item| match item {
            ChatItemView::Message(message) => Some(message.id.clone()),
            ChatItemView::Thinking(_) | ChatItemView::Tool(_) => None,
        })
        .expect("the streamed answer has an id");
    assert_eq!(
        last_id,
        format!("msg-{}", turns * 2),
        "a session of {turns} user turns is the session measured"
    );

    assert!(!sizes.is_empty(), "the pump pushed the scripted turn");
    assert!(
        sizes.iter().all(|size| size.total > 0),
        "every push carries a serialized slice"
    );

    Measured {
        turns,
        pushes: sizes.len(),
        seconds,
        sizes,
    }
}

#[test]
fn the_baseline_of_the_streamed_push_is_measured_and_printed() {
    // Two sessions, one burst each: the short chat and the long one. Nothing
    // here fails on a number - the numbers are the doc's Log (S5).
    let short = measure(SHORT_TURNS);
    let long = measure(LONG_TURNS);

    short.print();
    long.print();
    println!(
        "== stream-perf baseline: long vs short -> {:.2}x bytes/push, {:.2}x pushes/s ==",
        long.mean_total() / short.mean_total().max(1.0),
        (short.pushes as f64 / short.seconds) / (long.pushes as f64 / long.seconds).max(1e-9),
    );

    // What the harness pins, beyond having run: the long session's index is
    // bigger than the short one's, which is the cost S3 and S7 attack.
    let index_of =
        |measured: &Measured| mean(measured.index_pushes().iter().map(|size| size.user_index));
    assert!(
        index_of(&long) > index_of(&short),
        "the longer session carries a bigger user index"
    );
}

//! Bringing the children's events back into the pushed state (S2).
//!
//! The ROLE is the iced shell's (`crates/ui/src/subscription.rs::child_output`,
//! `app/chat_update.rs::on_chat`, `app/chat_closed.rs`), never its code: one
//! dedicated thread blocks on the tagged stream of every child, translates each
//! event with [`ChatRuntime::convert`] and the runtime clock, and a second one
//! folds the matching reducer input and pushes the slice as `state-changed`.
//! Neither runs on an async command or on one of the window's threads: a child
//! takes seconds to speak, and a blocked thread must never be the one that draws.
//!
//! Folding a child event is the one fold whose caller owns no executor, so the
//! commands that fold asks for are delivered here: [`pump`] folds through
//! [`AppStateHolder::fold_event`] and then hands the commands to
//! [`AppStateHolder::deliver_chat_commands`], so each one runs on a
//! `chat-command` worker thread off this one (chat-event-commands, S1-S4). A
//! fold the intent path takes is answered to that path instead, so nothing runs
//! twice.
//!
//! One event is more than a fold: the `get_state` reply a NEW chat's child sends
//! names the session file it opened, and the chat becomes the stored chat of
//! that file before the reply itself is folded (composer-dock L12, exactly what
//! the iced shell's `on_chat` did). Without it a chat started from New session
//! keeps the `new-N` name no sidebar row carries, so the row of a chat working
//! in the background had no mark to draw (the maintainer, 2026-12-13).
//!
//! The seam is [`spawn_pump`]: it takes a plain channel of ALREADY TRANSLATED
//! values, the runtime whose registry the moves go through, and the emit step as
//! a closure, so a test feeds events without a child and records the slices
//! without a window.
//!
//! The pump the app runs ([`spawn_coalesced_pump`]) is the same loop with the
//! slice's EMIT coalesced (`EmitGate`, stream-perf S1): every event is still
//! folded in arrival order and every command a fold asks for still leaves at
//! once, while the slices of a burst are shown at most once per 16 ms window -
//! the leading edge at once, the newest state at the window's end. The window's
//! deadline is the pump thread's own wait on the channel, so there is no timer
//! thread to leak: closing the source flushes the pending slot and ends the
//! thread.
//!
//! [`EventPump`] is where the two threads start, exactly once and lazily: the
//! first of `arm` (the window's emit step inside the gate, installed at
//! startup) and `feed` (the tagged stream plus the runtime, handed over when
//! `RuntimeExecutor` first builds its host) that finds the other one there
//! starts them. [`EventPump`] also owns their end: `stop` and `join` are what
//! the close flow runs between stopping the children and flushing the caches.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use gentle_app::{ChatId, Input};
use gentle_backend::chat_host::TaggedEvent;
use gentle_core::rpc::RpcEvent;
use gentle_runtime::chat_runtime::{session_file_of, ChatRuntime, Converted};
use gentle_runtime::clock;

use crate::bridge::AppStateHolder;
use crate::coalesce::EmitGate;
use crate::contract::ViewState;

/// How long the translating thread waits for the next event before it looks at
/// the stop signal. The host keeps its event channel open for its whole life, so
/// a blocking receive could never be woken for the close; a tenth of a second
/// costs nothing and bounds how long the close waits for this thread.
const IDLE: Duration = Duration::from_millis(100);

/// The one push of the pump: `state-changed` in the running app, a recorder in
/// a test.
pub type Push = Box<dyn Fn(ViewState) + Send + 'static>;

/// The one place the event threads start, and the reason they start once.
#[derive(Default)]
pub struct EventPump {
    holder: Arc<AppStateHolder>,
    /// The gate the pump's slices are coalesced through (stream-perf S1): the
    /// window's emit step lives inside it, installed before `arm` is called.
    gate: Mutex<Option<Arc<EmitGate>>>,
    /// The stream of every child's tagged events: taken OUT by the translator's
    /// thread when it starts, because that stream has one consumer and the pump
    /// is it.
    events: Mutex<Option<Receiver<TaggedEvent>>>,
    /// The runtime that reads the stream, kept for the WHOLE life of the run and
    /// never taken. A caller that only wants to ASK a child - the Settings load's
    /// packages read and the run's own explicit check (packages-status T1, S2,
    /// S7) - reads it through [`EventPump::runtime`], and the answer must stay
    /// there after the threads took the stream: taking it with the stream is what
    /// made every one of those reads answer "no host" on the one machine where a
    /// real child was running.
    runtime: Mutex<Option<Arc<ChatRuntime>>>,
    started: Mutex<bool>,
    /// Set by the close: the translating thread ends at its next look, and the
    /// pump behind it ends when that thread's sender drops.
    stop: Arc<AtomicBool>,
    /// The two threads, kept so the close can wait for them. Taken out (under
    /// this lock) by [`EventPump::join`], which joins them with no lock held.
    threads: Mutex<Vec<JoinHandle<()>>>,
}

impl EventPump {
    /// A pump that folds into `holder`, with no emit step and no source yet:
    /// both arrive during startup, in either order.
    pub fn new(holder: Arc<AppStateHolder>) -> Self {
        Self {
            holder,
            ..Self::default()
        }
    }

    /// The gate's emit step, installed once at startup, and the coalesced push
    /// the pump's thread runs: every child event is folded, and only the slice
    /// is coalesced.
    pub fn arm(&self, gate: Arc<EmitGate>) {
        *lock(&self.gate) = Some(gate);
        self.start_once();
    }

    /// The stream of every child's tagged events and the runtime that reads it,
    /// handed over once, when the executor builds its host.
    pub fn feed(&self, runtime: Arc<ChatRuntime>, events: Receiver<TaggedEvent>) {
        // The runtime is kept here AND handed to the translator: the stream has
        // one consumer, but every asker of a child needs the runtime for as long
        // as the run lasts.
        *lock(&self.runtime) = Some(Arc::clone(&runtime));
        *lock(&self.events) = Some(events);
        self.start_once();
    }

    /// The runtime the pump was fed, `None` until a host exists.
    ///
    /// Read-only on purpose: it never builds a host, starts a child or reads the
    /// machine, so a caller that only WANTS to ask a child - the Settings load's
    /// packages read (packages-status T1, S2) - can never start one by asking.
    pub fn runtime(&self) -> Option<Arc<ChatRuntime>> {
        lock(&self.runtime).clone()
    }

    /// Starts the translating thread and the pump behind it when both halves are
    /// here. Called from both `arm` and `feed`, so whichever arrives last starts
    /// them; the started flag keeps the other call, and every later one, out.
    fn start_once(&self) {
        let mut started = lock(&self.started);
        if *started {
            return;
        }
        // Check BOTH halves are there before taking either: taking one while the
        // other is missing would throw it away and the pump could never start.
        if lock(&self.gate).is_none() || lock(&self.events).is_none() {
            return;
        }
        let (Some(gate), Some(runtime), Some(events)) = (
            gate_of(&self.gate),
            lock(&self.runtime).clone(),
            events_of(&self.events),
        ) else {
            return;
        };
        *started = true;
        let (into, from) = channel();
        let translator =
            spawn_translator(Arc::clone(&runtime), events, into, Arc::clone(&self.stop));
        // The pump folds what the translator sends, and the registry the move
        // goes through is the translator's own runtime: one instance, two
        // threads, so an event converted a moment before the move lands. Its
        // slices go out coalesced (stream-perf S1): one per window at most, the
        // leading edge at once and the newest state at the window's end.
        let pump = spawn_coalesced_pump(from, Arc::clone(&self.holder), Some(runtime), gate);
        let mut threads = lock(&self.threads);
        threads.extend(translator);
        match pump {
            Ok(handle) => threads.push(handle),
            // Nothing can fall back: the executor keeps building children, so
            // the missing pump is a log line, never a panic. Its channel is
            // dropped here, and the translator ends on its first failed send.
            Err(error) => eprintln!("child event pump unavailable: {error}"),
        }
    }

    /// Tells the translating thread to end. The pump behind it follows, and
    /// [`EventPump::join`] waits for both.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// Waits at most `budget` for the two threads to end, and answers whether
    /// they did. Their handles are taken out under the lock and joined with no
    /// lock held, because a join blocks and nothing may hold this pump's lock
    /// while it does. `true` when no thread ever started: a run that opened no
    /// chat has nothing to wait for.
    pub fn join(&self, budget: Duration) -> bool {
        let threads: Vec<JoinHandle<()>> = std::mem::take(&mut *lock(&self.threads));
        if threads.is_empty() {
            return true;
        }
        let (done, wait) = channel();
        let spawned = std::thread::Builder::new()
            .name("chat-events-join".to_owned())
            .spawn(move || {
                for thread in threads {
                    let _ = thread.join();
                }
                let _ = done.send(());
            });
        match spawned {
            // A join thread that cannot start is a miss, exactly like a timeout:
            // the caller's deadline decides, and the close goes on.
            Err(error) => {
                eprintln!("child event join unavailable: {error}");
                false
            }
            Ok(_) => wait.recv_timeout(budget).is_ok(),
        }
    }
}

/// The gate, taken out: it is used once, by the pump's thread.
fn gate_of(gate: &Mutex<Option<Arc<EmitGate>>>) -> Option<Arc<EmitGate>> {
    lock(gate).take()
}

/// The tagged stream, taken out for the translator's thread.
fn events_of(events: &Mutex<Option<Receiver<TaggedEvent>>>) -> Option<Receiver<TaggedEvent>> {
    lock(events).take()
}

/// The translating thread: waits for the tagged stream, converts each event and
/// hands it to the pump. It ends when the stream disconnects - every child host
/// is gone - or when the close sets the stop signal, which is why it waits with
/// a timeout instead of blocking forever: the host holds the other end of that
/// channel for its whole life. A stop can still drop one event that is in the
/// channel at that moment, so the close need not fold the children's last
/// `Closed`: that fold only clears marks of a window that is going away.
fn spawn_translator(
    runtime: Arc<ChatRuntime>,
    events: Receiver<TaggedEvent>,
    into: Sender<Converted>,
    stop: Arc<AtomicBool>,
) -> Option<JoinHandle<()>> {
    let spawned = std::thread::Builder::new()
        .name("chat-events-translate".to_owned())
        .spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                let event = match events.recv_timeout(IDLE) {
                    Ok(event) => event,
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                let Some(converted) = runtime.convert(event, clock::now_ms()) else {
                    continue; // a chat nobody knows, or a line we do not model
                };
                if into.send(converted).is_err() {
                    break; // the pump is gone: nobody is left to fold
                }
            }
        });
    match spawned {
        Ok(handle) => Some(handle),
        Err(error) => {
            eprintln!("child event translator unavailable: {error}");
            None
        }
    }
}

/// The pump on its own thread. Its handle is what a test joins with a timeout,
/// and dropping the sender of `source` is what ends it.
pub fn spawn_pump(
    source: Receiver<Converted>,
    holder: Arc<AppStateHolder>,
    runtime: Option<Arc<ChatRuntime>>,
    push: Push,
) -> std::io::Result<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("chat-events".to_owned())
        .spawn(move || pump(source, &holder, runtime, push))
}

/// [`spawn_pump`] with the slices coalesced (stream-perf S1): what the running
/// app's [`EventPump`] starts.
pub fn spawn_coalesced_pump(
    source: Receiver<Converted>,
    holder: Arc<AppStateHolder>,
    runtime: Option<Arc<ChatRuntime>>,
    gate: Arc<EmitGate>,
) -> std::io::Result<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("chat-events".to_owned())
        .spawn(move || pump_coalesced(source, &holder, runtime, gate))
}

/// The pump itself: one translated event in, one pushed slice out, until the
/// channel disconnects. Folding goes through the same reducer the intents use,
/// and the chat commands that fold asks for are run here too
/// (chat-event-commands, S1-S4): the slice is pushed first, as the intent path
/// shows before it runs, and each command then goes to its own `chat-command`
/// worker thread - which is why this thread, the one that keeps delivering every
/// other chat's events, never waits on a child's pipe (S3).
pub fn pump(
    source: Receiver<Converted>,
    holder: &AppStateHolder,
    runtime: Option<Arc<ChatRuntime>>,
    push: Push,
) {
    pump_over(source, holder, runtime, Sink::Every(push));
}

/// The same pump with the slice's EMIT coalesced (stream-perf S1): every child
/// event is still folded here, in arrival order, and the commands a fold asks
/// for still leave at once - only the slice of a window's inner folds is held
/// back and shown once, at the window's end, as the state the holder then
/// holds (a superseded slice is never even built).
///
/// A fold that PANICS unwinds this thread - and the window it held open goes
/// with it: the pending slot is not flushed and no later event is folded, which
/// is the raw seam's own exposure (`pump` above dies the same way, only with the
/// slices it already pushed). Catching the panic was considered and is NOT done,
/// on purpose: the reducer is not unwind-safe - it moves a chat's state out of
/// its entry before reducing it (`crates/app/src/chats/apply.rs:45`,
/// `std::mem::take(&mut entry.state)`), so a fold that panicked has already
/// emptied the entry it was reducing, and continuing to fold or pushing that
/// half-updated state is worse than stopping. Nothing in the fold paths this
/// feature touches panics.
pub fn pump_coalesced(
    source: Receiver<Converted>,
    holder: &Arc<AppStateHolder>,
    runtime: Option<Arc<ChatRuntime>>,
    gate: Arc<EmitGate>,
) {
    // A failed emit of a slice carrying the user index resets the thread's
    // tracker, so the next push carries the index again instead of leaving the
    // web without one (stream-perf S3).
    let weak_holder = Arc::downgrade(holder);
    gate.on_failure(Arc::new(move || {
        if let Some(holder) = weak_holder.upgrade() {
            holder.forget_user_index_sent();
        }
    }));
    pump_over(source, holder, runtime, Sink::Coalesced(gate));
}

/// The pump's loop, whatever its sink: the same fold, the same commands, in the
/// same order, until the channel disconnects.
fn pump_over(
    source: Receiver<Converted>,
    holder: &AppStateHolder,
    runtime: Option<Arc<ChatRuntime>>,
    sink: Sink,
) {
    // The chats this pump already moved, in the order it moved them: an event
    // converted while the move was still in flight belongs to the stored chat,
    // never to the name it was sent under (which would put a second, empty chat
    // of the same session - and a second row's mark - beside the first).
    let mut moved: Vec<(ChatId, ChatId)> = Vec::new();
    while let Some(converted) = next_event(&source, holder, sink.gate()) {
        // Read before the fold takes it: a chat's own decoded event is the app's
        // proof that some child is alive and answerable (packages-status T4, S7).
        let alive = child_alive(&converted);
        let mut input = input_of(converted);
        // A chat started from New session becomes the stored chat of the file
        // its child reports, and it happens BEFORE the reply is folded: from
        // then on the event belongs to the stored chat (composer-dock L12).
        if let Some((from, to)) = rekey_of(&input, runtime.as_deref()) {
            sink.rekey(
                holder,
                Input::ChatRekeyed {
                    from: from.clone(),
                    to: to.clone(),
                },
            );
            moved.push((from, to));
        }
        for (from, to) in &moved {
            input = retarget(input, from, to);
        }
        let Folded {
            view,
            mark_moved,
            commands: chat_commands,
        } = sink.fold(holder, input);
        sink.show(view, mark_moved, holder);
        // The slice is shown first, then the run's automatic extensions check
        // starts on a thread of its own (until one check answers, T7): this thread
        // keeps delivering every chat's events and never waits on a child.
        if alive {
            holder.note_child_ready();
        }
        holder.deliver_chat_commands(chat_commands);
    }
}

/// What the pump does with the slice of one fold. `Every` pushes the slice its
/// fold built, one push per event (the seam every existing pump test drives and
/// the baseline harness measured). `Coalesced` hands the slice to the gate, which
/// shows a leading edge at once and the newest state of each window once.
enum Sink {
    Every(Push),
    Coalesced(Arc<EmitGate>),
}

impl Sink {
    /// The gate, for the coalesced sink: the other one has no window to wait on.
    fn gate(&self) -> Option<&EmitGate> {
        match self {
            Sink::Every(_) => None,
            Sink::Coalesced(gate) => Some(gate),
        }
    }

    /// The fold of one input, with the slice it answers: the raw seam folds for
    /// its slice, the coalesced one folds with no slice built and answers
    /// whether the fold moved a chat's activity mark (stream-perf S1).
    fn fold(&self, holder: &AppStateHolder, input: Input) -> Folded {
        match self {
            Sink::Every(_) => {
                let (view, commands) = holder.fold_event(input);
                Folded {
                    view: Some(view),
                    mark_moved: false,
                    commands,
                }
            }
            Sink::Coalesced(_) => {
                let (commands, mark_moved) = holder.fold_event_only(input);
                Folded {
                    view: None,
                    mark_moved,
                    commands,
                }
            }
        }
    }

    /// The rekey fold, which pushes the slice it leaves (composer-dock L12): the
    /// raw seam pushes it at once, the coalesced one through the same window as
    /// the reply that follows it.
    fn rekey(&self, holder: &AppStateHolder, input: Input) {
        match self {
            Sink::Every(push) => push(holder.fold_input(input)),
            Sink::Coalesced(gate) => {
                holder.fold_input_only(input);
                if let Err(error) = gate.after_fold(|| holder.push_view()) {
                    eprintln!("state-changed could not be emitted: {error}");
                }
            }
        }
    }

    /// Shows the slice of one fold: the raw seam pushes the one its fold built,
    /// the coalesced gate shows it at once when the fold MOVED a chat's activity
    /// mark (S1's exception) or at a leading edge, and holds the rest for the
    /// window's trailing flush, which builds the state THEN.
    fn show(&self, view: Option<ViewState>, mark_moved: bool, holder: &AppStateHolder) {
        match self {
            Sink::Every(push) => {
                push(view.expect("the raw seam's fold answers the slice it pushes"));
            }
            Sink::Coalesced(gate) => {
                let shown = if mark_moved {
                    gate.after_mark(|| holder.push_view())
                } else {
                    gate.after_fold(|| holder.push_view())
                };
                if let Err(error) = shown {
                    eprintln!("state-changed could not be emitted: {error}");
                }
            }
        }
    }
}

/// What one fold of the pump answers when it is not the slice itself.
struct Folded {
    view: Option<ViewState>,
    /// Whether the fold moved any chat's activity mark (stream-perf S1's
    /// exception).
    mark_moved: bool,
    commands: Vec<gentle_app::ChatCommand>,
}

/// The trailing flush of one closed window: the newest state the holder holds,
/// shown once. A push that cannot be emitted is a log line, as every pump push
/// is.
fn flush_coalesced(gate: &EmitGate, holder: &AppStateHolder) {
    if let Err(error) = gate.flush(|| holder.push_view()) {
        eprintln!("state-changed could not be emitted: {error}");
    }
}

/// The next translated event, flushing the coalesced window when its deadline
/// passes. `None` when the source is gone - after one last flush, so the newest
/// state of an open window is never lost on the close.
///
/// The coalesced sink waits with the window's own remaining time instead of a
/// timer thread, so the deadline is this thread's wait and the close needs no
/// other thread joined.
fn next_event(
    source: &Receiver<Converted>,
    holder: &AppStateHolder,
    gate: Option<&EmitGate>,
) -> Option<Converted> {
    let Some(gate) = gate else {
        return source.recv().ok();
    };
    loop {
        if let Some(deadline) = gate.deadline() {
            let now = Instant::now();
            if now >= deadline {
                flush_coalesced(gate, holder);
                continue;
            }
            match source.recv_timeout(deadline - now) {
                Ok(converted) => return Some(converted),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    flush_coalesced(gate, holder);
                    return None;
                }
            }
        }
        match source.recv() {
            Ok(converted) => return Some(converted),
            Err(_) => return None,
        }
    }
}

/// The rekey one translated value asks for: the reply a fresh chat's child sends
/// to `get_state` names the session file it opened, and from then on the chat IS
/// that session's chat ([`ChatId::of_session`]).
///
/// Only a chat with no session file is a candidate: a stored chat's `get_state`
/// reply names the file it already has, so re-asking changes nothing. The rest is
/// the registry's (`ChatKeys::rekey` answers `None` for a chat it does not know as
/// new), which is what keeps it exact: one move per chat, ever.
fn rekey_of(input: &Input, runtime: Option<&ChatRuntime>) -> Option<(ChatId, ChatId)> {
    let (chat, event) = chat_event_of(input)?;
    if chat.session_path().is_some() {
        return None;
    }
    let RpcEvent::Response(response) = event else {
        return None;
    };
    let path = session_file_of(response)?;
    let moved = runtime?.rekey(chat, path)?;
    Some((chat.clone(), moved.id))
}

/// The chat and the event one reducer input carries, when it is a child's event.
fn chat_event_of(input: &Input) -> Option<(&ChatId, &RpcEvent)> {
    match input {
        Input::ChatEvent { chat, event } | Input::ChatEventAt { chat, event, .. } => {
            Some((chat, event))
        }
        _ => None,
    }
}

/// The same input folded under the chat it now names: the id a chat took when it
/// became stored, for anything translated under the name it had before.
///
/// EVERY per-chat input is rewritten, not only the decoded events. A stderr line
/// or a child's close translated a moment before the move would otherwise land on
/// an id the app no longer holds - and both CREATE an entry for the id they name
/// (`Chats::record_stderr`, `Chats::ended_now`): a ghost chat in the open count
/// and a death notice naming an id nobody sees, while the chat the close is
/// really about is never stopped, so it keeps its working mark, the slot it holds
/// and the prompt waiting for that slot.
fn retarget(mut input: Input, from: &ChatId, to: &ChatId) -> Input {
    match chat_of_mut(&mut input) {
        Some(chat) if *chat == *from => *chat = to.clone(),
        _ => {}
    }
    input
}

/// The chat one reducer input names, when it names one.
///
/// No `Intent` is here: the pump folds none, and every input a child produces -
/// its decoded events, its stderr lines, its close - names its chat in a field of
/// its own. `ChatRekeyed` is the pump's OWN input, built after this decision, so
/// the ids it carries are never rewritten.
fn chat_of_mut(input: &mut Input) -> Option<&mut ChatId> {
    match input {
        Input::ChatEvent { chat, .. }
        | Input::ChatEventAt { chat, .. }
        | Input::ChatFailed { chat, .. }
        | Input::ChatClosed { chat, .. }
        | Input::ChatStderr { chat, .. }
        | Input::ChatOpened { chat }
        | Input::HelperStopped { chat, .. } => Some(chat),
        _ => None,
    }
}

/// Whether one translated value is a chat's own DECODED event - the proof its
/// child is up and talking, which is the only moment the desktop channel exists
/// to be asked (packages-status T4, S7).
///
/// A stderr line and a close are not: one is a line before any answer, the other
/// is the child going away.
fn child_alive(converted: &Converted) -> bool {
    matches!(
        converted,
        Converted::Input(Input::ChatEvent { .. } | Input::ChatEventAt { .. })
    )
}

/// The reducer input one translated event folds as, named the way the iced
/// shell's `on_chat` names it: a decoded event, one stderr line, a closed child.
fn input_of(converted: Converted) -> Input {
    match converted {
        Converted::Input(input) => input,
        Converted::Stderr { chat, line } => {
            eprintln!("[{}] {line}", chat.label());
            Input::ChatStderr { chat, line }
        }
        Converted::Closed { chat, expected } => {
            if expected {
                eprintln!("[{}] child stopped by the host", chat.label());
            } else {
                eprintln!("[{}] child exited", chat.label());
            }
            Input::ChatClosed { chat, expected }
        }
    }
}

/// A lock that survives a poisoned mutex: nothing here may panic because a
/// thread died holding one.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

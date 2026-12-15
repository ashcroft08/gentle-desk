//! Coalescing the state pushes (odd/tasks/stream-perf.md, S1).
//!
//! The child-event pump keeps folding EVERY event exactly as it did: the fold
//! and the per-chat commands a fold asks for (`deliver_chat_commands`) still run
//! per event, immediately. What is throttled is only the EMIT of the slice, and
//! only for the pump's pushes: at most one push per frame, 16 ms ([`WINDOW`]),
//! with the newest state always winning.
//!
//! The shape is the leading edge plus a trailing flush:
//!
//! - the FIRST fold of an idle period is shown at once (leading edge), so the
//!   first character of a reply never waits for a timer;
//! - the folds that arrive inside the following window do not build or push a
//!   slice of their own: they set one pending slot, and the last of them wins;
//! - when the window ends the pending slot is flushed once, as the state the
//!   holder holds at that moment (`AppStateHolder::view`), so the final state of
//!   a burst is always emitted at or after its last fold and a superseded slice
//!   is never even built. "Once" is per WINDOW, not per state: when the last fold
//!   of a window also moved a chat's activity mark (below), the mark's own slice
//!   already carried that same newest state, so the window's trailing flush
//!   repeats it - what the gate guarantees is that no fold is skipped and no
//!   stale state follows a newer one, never that a state travels exactly one
//!   push.
//!
//! One fold is excepted from the window: a fold that MOVES a chat's activity
//! mark (a chat starts or stops working, a dialog is waiting, a child ends) is
//! shown AT ONCE (`EmitGate::after_mark`). The web side reads "a reply finished"
//! and "the user is needed" by comparing two CONSECUTIVE PUSHED slices
//! (`apps/desktop/src/notifications/detect.ts`), so a mark that lived inside one
//! 16 ms window - a turn that starts and settles within a frame - would hide the
//! transition from the tone and the toast. That is S1's one exception and it is
//! recorded in `odd/tasks/stream-perf.md`.
//!
//! Every OTHER push of the run is IMMEDIATE: the intent path (a command's
//! returned `ViewState` and the slice it pushes), the session list, the phone's
//! reads and the shell's own sinks all show their slice at once, exactly as
//! before. They share this gate's sink mutex, and every slice is BUILT AND
//! EMITTED while that mutex is held (`EmitGate::show`; [`EmitGate::immediate`]
//! takes the same mutex for a slice the caller already built): the pushes of a
//! run leave the gate one at a time, so a slice built from an older state can
//! never be emitted after a newer one - a push that takes the mutex later builds
//! from the state that is current when it does. A pending slot of the pump's
//! window can therefore never be emitted after a newer immediate push.
//!
//! One exposure is older than this gate and is kept as it was: a caller that
//! hands over a slice it built BEFORE the call (the intent path's own fold, or a
//! command that returns the slice it folds) can still see another thread's fold
//! land between that fold and the emit, so its already-built slice may repeat an
//! older state - exactly as it could on the uncoalesced path, where every push
//! was emitted that way. The pump's slices never have it, because they are built
//! at the moment they are emitted.
//!
//! Lock order, for the sink mutex this module owns: sink mutex FIRST, then the
//! state locks a `slice` closure reads (`AppStateHolder::view`). No caller of
//! this gate holds a state lock when it enters - every immediate caller hands
//! over a view it built before the call - so the two orders cannot cross and the
//! pair cannot deadlock.
//!
//! There is no timer thread here: the pump thread owns its window and waits for
//! the next event with the window's remaining time (`events::pump`), so closing
//! the source flushes the pending slot and ends that thread - nothing is left
//! running behind a close.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::commands::Emit;
use crate::contract::ViewState;

/// The coalescing window: one frame of a 60 Hz display. Shorter buys nothing a
/// webview could draw, longer would put two frames of lag on the first
/// character of a reply (S1).
pub const WINDOW: Duration = Duration::from_millis(16);

/// What runs when a slice that CARRIED the user index failed to leave the gate:
/// the holder resets its index tracker so the NEXT push carries the index again
/// (stream-perf S3).
pub type EmitFailure = Arc<dyn Fn() + Send + Sync>;

/// The one gate every state push of a run goes through: the pump's coalesced
/// pushes on one side, every immediate push on the other.
pub struct EmitGate {
    /// The real push step: `state-changed` on the window in the running app, a
    /// recorder in a test. Replaced once at startup (`Bridge::arm_emit` /
    /// `Bridge::with_emit`); before that it shows nothing, which is a run with
    /// no window.
    sink: Mutex<Emit>,
    /// Called when the sink refuses a slice that carried the user index: the
    /// tracker that said the index was delivered is reset, so the next push
    /// repairs what the web never received.
    on_failure: Mutex<Option<EmitFailure>>,
    /// How long a window stays open from its leading edge: [`WINDOW`] in the
    /// app, another span only where a test needs it not to race its own script.
    span: Duration,
    /// The pump's open window, touched by the pump thread only.
    window: Mutex<Window>,
}

/// The open window of the coalesced side: `None` while idle, so the next fold
/// is a leading edge again.
#[derive(Default)]
struct Window {
    /// When the open window ends, `None` while no window is open.
    deadline: Option<Instant>,
    /// Whether any fold arrived inside the open window: the trailing flush then
    /// owes the caller one slice.
    pending: bool,
}

impl EmitGate {
    /// A gate over the default window, one frame ([`WINDOW`]).
    pub fn new() -> Arc<Self> {
        Self::with_window(WINDOW)
    }

    /// A gate over another window: the default is the app's, and a test widens
    /// or narrows it so its scripted burst never depends on how fast the machine
    /// folds.
    pub fn with_window(span: Duration) -> Arc<Self> {
        Arc::new(Self {
            sink: Mutex::new(Arc::new(|_view: &ViewState| Ok(()))),
            on_failure: Mutex::new(None),
            span,
            window: Mutex::new(Window {
                deadline: None,
                pending: false,
            }),
        })
    }

    /// Installs what a failed emit of a slice carrying the user index does: the
    /// holder forgets the `(chat, revision)` its build advanced, so the next
    /// push carries the index again. Installed by `Bridge::new` and by
    /// [`crate::events::pump_coalesced`].
    pub fn on_failure(&self, failure: EmitFailure) {
        *lock(&self.on_failure) = Some(failure);
    }

    /// Installs the real push step: the window's `state-changed` event, or a
    /// recorder in a test. Called once at startup, or by `Bridge::with_emit`. It
    /// takes the sink mutex, so it waits for a push already in flight and no
    /// push can be emitted half-installed.
    pub fn install(&self, emit: Emit) {
        *lock(&self.sink) = emit;
    }

    /// The IMMEDIATE push of this gate, as the [`Emit`] the bridge hands its own
    /// paths (the intent path, the session list, the phone's reads): the slice
    /// is shown at once and never waits on the pump's window.
    pub fn immediate_emit(self: &Arc<Self>) -> Emit {
        let gate = Arc::clone(self);
        Arc::new(move |view: &ViewState| gate.immediate(view))
    }

    /// Shows `view` at once: what every push the UI awaits takes. The slice is
    /// the caller's own (a command's returned `ViewState`, or the slice of a fold
    /// it just ran), and it is emitted under the SAME sink mutex every other push
    /// of this gate takes (`show`), so the pushes of a run leave the gate one at
    /// a time and in the order they took it.
    ///
    /// The pump's open window is left as it is: its pending slot, if any, is
    /// flushed as the state the holder holds THEN, built under that same mutex,
    /// which is never older than this slice.
    pub fn immediate(&self, view: &ViewState) -> Result<(), String> {
        let sink = lock(&self.sink);
        let result = sink(view);
        if result.is_err() {
            self.failed(view);
        }
        result
    }

    /// One fold of the child-event pump finished: `slice` builds its slice, and
    /// is called ONLY when the fold has to be shown now. The first fold of an
    /// idle period opens the window and is shown at once (leading edge); a fold
    /// inside the open window only marks the pending slot, which wins the
    /// trailing flush with the window's last fold.
    pub fn after_fold(&self, slice: impl FnOnce() -> ViewState) -> Result<(), String> {
        let leading = {
            let mut window = lock(&self.window);
            match window.deadline {
                None => {
                    window.deadline = Some(Instant::now() + self.span);
                    true
                }
                Some(_) => {
                    window.pending = true;
                    false
                }
            }
        };
        if leading {
            self.show(slice)
        } else {
            Ok(())
        }
    }

    /// One fold of the child-event pump finished and it MOVED a chat's activity
    /// mark: the slice is shown AT ONCE, whatever the window holds (S1's
    /// exception, see the module docs).
    ///
    /// The window itself is left alone: one already open keeps its deadline and
    /// its pending slot, and an idle gate opens one here exactly as a leading
    /// edge does - so a fold that follows still waits for the window's end and a
    /// turn that ends within the frame still has its settled state flushed.
    pub fn after_mark(&self, slice: impl FnOnce() -> ViewState) -> Result<(), String> {
        {
            let mut window = lock(&self.window);
            if window.deadline.is_none() {
                window.deadline = Some(Instant::now() + self.span);
            }
        }
        self.show(slice)
    }

    /// When the open window ends, `None` while the pump is idle: what the pump
    /// thread waits for before it reads the next event.
    pub fn deadline(&self) -> Option<Instant> {
        lock(&self.window).deadline
    }

    /// The window closed: shows the newest state ONCE when a fold arrived inside
    /// it, and idles the gate so the next fold is a leading edge again. `slice`
    /// builds the state the holder holds NOW - never a stored slice, so the
    /// trailing flush is at least as new as every push shown before it.
    pub fn flush(&self, slice: impl FnOnce() -> ViewState) -> Result<(), String> {
        let owed = {
            let mut window = lock(&self.window);
            window.deadline = None;
            std::mem::replace(&mut window.pending, false)
        };
        if owed {
            self.show(slice)
        } else {
            Ok(())
        }
    }

    /// The one place a slice reaches the sink: the slice is BUILT AND EMITTED
    /// with the sink mutex held (`slice` builds it, e.g. `AppStateHolder::view`).
    ///
    /// That mutex is what makes the ordering rule hold: no other push of this
    /// gate can land between the state a slice is built from and the moment it
    /// leaves the gate, and a push that takes the mutex later builds from the
    /// state that is current when it does. The sink itself runs under the mutex
    /// too - the push is slow (it serializes the whole slice) and two pushes must
    /// not be reordered inside it either.
    ///
    /// Lock order: this mutex first, then the state locks `slice` reads; see the
    /// module docs for why that pair cannot deadlock.
    fn show(&self, slice: impl FnOnce() -> ViewState) -> Result<(), String> {
        let sink = lock(&self.sink);
        let view = slice();
        let result = sink(&view);
        if result.is_err() {
            self.failed(&view);
        }
        result
    }

    /// Resets the index tracker when a slice carrying an index failed to leave
    /// the gate: the web never received it, so the next push must carry it again.
    /// Called with the sink mutex held, so no later push can build from the
    /// stale tracker before the reset lands.
    fn failed(&self, view: &ViewState) {
        if view.user_index.is_none() {
            return;
        }
        let hook = lock(&self.on_failure).clone();
        if let Some(hook) = hook {
            hook();
        }
    }
}

/// A lock that survives a poisoned mutex: nothing here may panic because a
/// thread died holding one.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

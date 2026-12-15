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
//! - when the window ends the pending slot is flushed ONCE, as the state the
//!   holder holds at that moment (`AppStateHolder::view`), so the final state of
//!   a burst is always emitted and a superseded slice is never even built.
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
//! before. They share this gate so that the ordering rule can hold: the flush
//! builds its slice at the moment it emits, which is never older than an
//! immediate slice shown before it - whatever the open window was holding. A
//! pending slot can therefore never be emitted after a newer immediate push.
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

/// The one gate every state push of a run goes through: the pump's coalesced
/// pushes on one side, every immediate push on the other.
pub struct EmitGate {
    /// The real push step: `state-changed` on the window in the running app, a
    /// recorder in a test. Replaced once at startup (`Bridge::arm_emit` /
    /// `Bridge::with_emit`); before that it shows nothing, which is a run with
    /// no window.
    sink: Mutex<Emit>,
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
            span,
            window: Mutex::new(Window {
                deadline: None,
                pending: false,
            }),
        })
    }

    /// Installs the real push step: the window's `state-changed` event, or a
    /// recorder in a test. Called once at startup, or by `Bridge::with_emit`.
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

    /// Shows `view` at once: what every push the UI awaits takes. The pump's
    /// open window is left as it is - its pending slot, if any, is flushed as the
    /// state the holder holds THEN, which is never older than this slice.
    pub fn immediate(&self, view: &ViewState) -> Result<(), String> {
        self.show(view)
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
            self.show(&slice())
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
        self.show(&slice())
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
            self.show(&slice())
        } else {
            Ok(())
        }
    }

    /// The one place a slice reaches the sink, with no gate lock held while the
    /// push runs (a push can be slow: it serializes the whole slice).
    fn show(&self, view: &ViewState) -> Result<(), String> {
        let sink = lock(&self.sink).clone();
        sink(view)
    }
}

/// A lock that survives a poisoned mutex: nothing here may panic because a
/// thread died holding one.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

//! The three S2 moments (web-push T4, L3/L6 mapping) and what the fold detects.
//!
//! - a `Confirm` dialog appearing is "un agente te necesita" (`needs-you`);
//! - a `Select` / `Input` / `Editor` dialog appearing is "hay una pregunta
//!   pendiente" (`question`);
//! - an `AgentEnd` without a retry (or `AgentSettled`) is "terminó una
//!   respuesta" (`done`).
//!
//! Nothing else is a moment, and no dialog, prompt or message text ever enters
//! this type: a [`Moment`] carries the kind, the chat id and the chat title,
//! which is exactly the three fields the encrypted payload may carry.

use gentle_core::chat::Dialog;
use gentle_core::rpc::RpcEvent;

/// The three fixed moments of S2/L6. There are no per-kind switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MomentKind {
    /// A `Confirm` dialog appeared: "un agente te necesita".
    NeedsYou,
    /// A `Select`, `Input` or `Editor` dialog appeared: "hay una pregunta pendiente".
    Question,
    /// A response finished without a retry: "terminó una respuesta".
    Done,
}

impl MomentKind {
    /// The stable wire spelling of the kind, the only kind value a payload has.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs-you",
            Self::Question => "question",
            Self::Done => "done",
        }
    }
}

/// One push moment: the kind, the chat's opaque id and its title. Never any
/// dialog or message text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moment {
    pub kind: MomentKind,
    /// The id the phone's own snapshots use (`ChatId::as_str`).
    pub chat_id: String,
    /// The chat title only, never the chat's folder path or any message text.
    pub title: String,
}

/// The mapping a `Dialog` kind takes (L3, L6).
pub(crate) fn dialog_kind(dialog: &Dialog) -> MomentKind {
    match dialog {
        Dialog::Confirm { .. } => MomentKind::NeedsYou,
        Dialog::Select { .. } | Dialog::Input { .. } | Dialog::Editor { .. } => {
            MomentKind::Question
        }
    }
}

/// The distinct moments present in a chat's pending dialog list, in arrival
/// order. Two pending `Select` dialogs are one `Question` moment for the chat.
pub(crate) fn dialog_kinds(dialogs: &[Dialog]) -> Vec<MomentKind> {
    let mut kinds = Vec::new();
    for dialog in dialogs {
        let kind = dialog_kind(dialog);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds
}

/// What a chat event itself says about a moment or a turn boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EventMoment {
    /// A turn started (or the first event after a start): forget a prior done
    /// latch so the next finish is a new `Done` moment.
    Started,
    /// The provider announced a retry (`AgentEnd { will_retry: Some(true) }`):
    /// not "terminó una respuesta", and it clears an earlier done latch.
    Retry,
    /// A response finished without a retry: `AgentEnd` with `will_retry` false
    /// or absent, or `AgentSettled`.
    Done,
}

/// Map one RPC event to its moment role. `AgentEnd { will_retry: Some(true) }`
/// is the only finish that is not `Done`; `AgentSettled` has no retry flag and
/// is the settled end of a turn.
pub(crate) fn event_signal(event: &RpcEvent) -> Option<EventMoment> {
    match event {
        RpcEvent::AgentStart | RpcEvent::TurnStart => Some(EventMoment::Started),
        RpcEvent::AgentEnd {
            will_retry: Some(true),
        } => Some(EventMoment::Retry),
        RpcEvent::AgentEnd { .. } | RpcEvent::AgentSettled => Some(EventMoment::Done),
        _ => None,
    }
}

/// What one fold hands the notifier once the app-state lock is released: the
/// candidate moments and the chats whose done latch the fold resets.
#[derive(Debug, Clone, Default)]
pub(crate) struct FoldMoments {
    pub moments: Vec<Moment>,
    pub reset_done: Vec<String>,
}

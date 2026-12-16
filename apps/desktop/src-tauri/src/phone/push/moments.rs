//! The three S2 moments (web-push T4, L3/L6 mapping) and what the fold detects.
//!
//! - a `Confirm` dialog appearing is "un agente te necesita" (`needs-you`);
//! - a `Select` / `Input` / `Editor` dialog appearing is "hay una pregunta
//!   pendiente" (`question`);
//! - an `AgentEnd` without a retry (or `AgentSettled`) is "terminó una
//!   respuesta" (`done`).
//!
//! Nothing else is a moment. A [`Moment`] carries the kind, the chat id, the
//! chat title, the optional workspace label and the pending dialog's own line:
//! no dialog prompt, transcript or model output ever enters it beyond that one
//! bounded line, which the sender cuts before it is encrypted (phone-redesign
//! T5, S1).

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

/// One push moment: the kind, the chat's opaque id and title, plus the
/// optional workspace label and the pending dialog's own line (T5 content).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moment {
    pub kind: MomentKind,
    /// The id the phone's own snapshots use (`ChatId::as_str`).
    pub chat_id: String,
    /// The chat title only, never the chat's folder path.
    pub title: String,
    /// The workspace label (`SessionItem::project`), never its folder path.
    pub workspace: Option<String>,
    /// The pending dialog's own line, absent for a finished reply.
    pub message: Option<String>,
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

/// The one line a pending dialog shows for the notification body: a confirm's
/// message (its title when the message is empty) and the title of the others.
/// Trimmed, or absent when what it holds is only whitespace.
pub(crate) fn dialog_message(dialog: &Dialog) -> Option<String> {
    let text = match dialog {
        Dialog::Confirm { title, message, .. } => {
            if message.trim().is_empty() {
                title
            } else {
                message
            }
        }
        Dialog::Select { title, .. }
        | Dialog::Input { title, .. }
        | Dialog::Editor { title, .. } => title,
    };
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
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

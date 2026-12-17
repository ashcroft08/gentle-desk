//! Inputs about one chat that are not events from its child: a command that did
//! not reach it, the stderr its child printed, the session file a new chat
//! learned, and its child going away.

use gentle_core::helpers::HelperStatus;
use gentle_core::i18n::messages;

use crate::chats::{queue, ChatId};
use crate::input::Effects;
use crate::notices::{push_action_notice, push_notice};
use crate::state::{AppState, NoticeAction, NoticeLevel};

/// A per-chat command failed: an error notice naming the chat, and nothing else
/// changes. The chat keeps its thread and its place, and the other children are
/// untouched. Whether it was a failed start or a failed send, the chat's opening
/// phase is over, so the opening mark never sticks.
pub(crate) fn failed(mut state: AppState, chat: &ChatId, message: &str) -> AppState {
    state.chats.clear_opening(chat);
    push_notice(
        &mut state,
        NoticeLevel::Error,
        format!("{}: {message}", chat.label()),
    );
    state
}

/// A new chat became the stored chat its child reported: its state, its
/// foreground mark and a finished turn nobody has read all move with it.
pub(crate) fn rekeyed(mut state: AppState, from: &ChatId, to: ChatId) -> AppState {
    state.chats.rekey(from, to);
    state
}

/// One helper of `chat` was stopped at the user's ask (helper-stop S2): its card
/// and its thread read `Cancelled` from now on, which both windows draw as the
/// `Ended` mark. Nothing else moves: the chat keeps running (this is not a turn
/// ending, so no slot is freed and no queued prompt goes out), its other helpers
/// keep their marks, and the open thread stays open.
///
/// The end time is left alone on purpose: the child's own frame carries the real
/// one (`gentle_core::helpers::merge_tasks` never re-derives a terminal status),
/// and a mark without one simply sorts last among the finished helpers until it
/// arrives. A chat or a task the state does not know changes nothing - the stop
/// already happened in the child, and a task it stopped reporting has no card to
/// re-mark - and no chat is created for an id the app never opened.
pub(crate) fn helper_stopped(mut state: AppState, chat: &ChatId, helper_id: &str) -> AppState {
    let marked = state
        .chats
        .state(chat)
        .is_some_and(|chat| chat.helpers.tasks.iter().any(|task| task.id == helper_id));
    if marked {
        let chat = state.chats.chat_mut(chat);
        if let Some(task) = chat
            .helpers
            .tasks
            .iter_mut()
            .find(|task| task.id == helper_id)
        {
            task.status = HelperStatus::Cancelled;
        }
    }
    state
}

/// One chat's child is gone.
///
/// An expected stop — the host reaped it, made room for another chat, closed it
/// or shut down — leaves the chat just idle and says nothing: its next open
/// starts a fresh child through `--session`. An unexpected death of any chat,
/// foreground or background, ends that chat and leaves one notice naming it,
/// with the Restart that brings it back (S3). Nothing here is fatal for the
/// window: every other chat keeps its child.
pub(crate) fn closed(mut state: AppState, chat: &ChatId, expected: bool) -> (AppState, Effects) {
    // A chat this run closed is gone for good: the child that goes away is the one
    // its close was stopping, so it says nothing and it is certainly not a
    // Restart to offer (packages-status S7: the entry this would make is the count
    // the Updates gate reads).
    if state.chats.is_closed(chat) {
        return (state, Effects::default());
    }
    // A working chat whose child goes away frees the slot it held, whatever
    // stopped the child: both an expected stop and a death free it.
    let freed = state.chats.stop_working(chat);
    // The opening phase was for a child that is now gone, whatever stopped it.
    state.chats.clear_opening(chat);
    // A queued prompt can never be sent to a child that is gone: an expected
    // stop drops it silently, an unexpected death leaves its notice.
    queue::drop_of(&mut state.chats, chat);
    if expected {
        state.chats.clear_ended(chat);
    } else {
        state.chats.ended_now(chat);
        push_death_notice(&mut state, chat);
    }
    let chat_commands = if freed {
        queue::release(&mut state.chats)
    } else {
        Vec::new()
    };
    (
        state,
        Effects {
            commands: Vec::new(),
            chat_commands,
        },
    )
}

/// The one notice a death leaves. Extensions repeat themselves, so the notice is
/// deduplicated by text: a chat that dies twice shows one row, and that row still
/// carries the Restart. The last stderr lines the child left, if any, are the
/// reason, so the user learns why it died (a stored working directory that is
/// gone says so, for instance). The reason is capped at 240 characters so three
/// lines of stderr do not make a wall of text: the joined reason is cut at a
/// character boundary and closed with `…`, losing only its tail.
pub(crate) fn push_death_notice(state: &mut AppState, chat: &ChatId) {
    let reason = cap_reason(state.chats.stderr_of(chat).join(" · "));
    let language = state.language();
    let label = chat.label();
    let text = if reason.is_empty() {
        messages::death_notice(language, &label)
    } else {
        messages::death_notice_with_reason(language, &label, &reason)
    };
    push_action_notice(
        state,
        NoticeLevel::Error,
        text,
        NoticeAction::RestartChat(chat.clone()),
    );
}

/// Caps the joined reason at 240 characters (the ellipsis not included). Each
/// line of the ring is at most 200 characters, so a first line that alone fits
/// is never cut; a cut inside the joined reason lands after whole characters.
fn cap_reason(reason: String) -> String {
    const REASON_CAP: usize = 240;
    if reason.chars().count() <= REASON_CAP {
        return reason;
    }
    let mut capped: String = reason.chars().take(REASON_CAP).collect();
    capped.push('…');
    capped
}

/// Keeps one stderr line of that chat's child in its bounded ring (S3): the
/// reason a death notice reports, if the child ever dies. It is not a notice
/// while the child is alive.
pub(crate) fn stderr(mut state: AppState, chat: &ChatId, line: &str) -> AppState {
    state.chats.record_stderr(chat, line);
    state
}

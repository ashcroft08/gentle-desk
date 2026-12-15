//! The thread's shell-owned slice: the user-message index the rail draws and the
//! open history window (thread-navigation T1, S2, S4).
//!
//! Both are shell-owned for the same reason the session mode's and the chat
//! profile's views are: `crates/app` carries no rail and no window - the reducer's
//! transcript is the session's rows, and WHICH of them a frame draws is a view
//! question. Three rules, and they are the whole of this module:
//!
//! - the index is built from the SESSION's rows, all of them, so it is complete
//!   where the pushed tail is not, and it is cached: a delta of a running reply
//!   moves the session's row count and rebuilds nothing
//!   ([`UserIndex::refresh`](crate::view::user_index::UserIndex));
//! - a window is opened only for the FOREGROUND chat, because it is the thread on
//!   screen that draws it - an id for a chat the user is not looking at selects
//!   nothing, and no window waits to surprise them later;
//! - a window is FROZEN when it opens (see [`ThreadWindow`]): the session keeps
//!   growing behind it and the drawn rows do not, which is the artboard's stated
//!   cost and the reason going back to the tail is an intent rather than a scroll.
//!
//! The rows themselves are the reducer's: nothing here reads a file or asks a
//! child, so a jump answers in the push it causes and no "loading" state belongs
//! to the store.

use gentle_app::AppState;
use gentle_core::chat::ChatState;

use super::{lock, AppStateHolder};
use crate::state_view::ThreadParts;
use crate::view::user_index::UserIndex;
use crate::view::window::ThreadWindow;

/// What the shell keeps for the thread, one value inside one lock: the index of
/// the chat on screen, the one window that may be open, and the index the last
/// PUSH sent (stream-perf S3), so an unchanged index is omitted instead of cloned.
#[derive(Debug, Default)]
pub(crate) struct ThreadState {
    index: UserIndex,
    window: Option<ThreadWindow>,
    /// The `(chat, revision)` of the last index a push carried. `None` before
    /// any push sent one, so the first push always carries the index.
    sent: Option<(String, u32)>,
}

impl ThreadState {
    /// The thread parts of the push being built, from the state it is built from.
    ///
    /// The index is kept up to date here rather than in a fold: it is derived from
    /// a transcript the reducer owns, and the one thing a cache needs is the
    /// transcript the push is about to carry.
    ///
    /// `push` decides whether the slice is a state-changed push (it dedupes the
    /// index by chat and revision and advances the tracker) or a fresh read
    /// (`get_view_state`, a reload): a fresh read ALWAYS carries the index and
    /// leaves the push tracker alone, so a webview that reloaded can never miss
    /// it.
    pub(crate) fn parts<'a>(
        &'a mut self,
        chat: Option<&'a str>,
        thread: Option<&ChatState>,
        push: bool,
    ) -> ThreadParts<'a> {
        if let (Some(chat), Some(thread)) = (chat, thread) {
            self.index.refresh(chat, thread);
        }
        let Self {
            index,
            window,
            sent,
        } = self;
        ThreadParts {
            user_index: chat.and_then(|chat| index.view_for(chat).map(|index| (chat, index))),
            window: window.as_ref(),
            sent: push.then_some(sent),
        }
    }
}

/// The thread parts of one push: `thread` is the holder's cache, lent out for the
/// length of the slice (the index is borrowed, never cloned twice) and brought up
/// to date with `state`. `push` is true for a state-changed push and false for a
/// fresh read.
pub(super) fn parts<'a>(
    thread: &'a mut ThreadState,
    state: &'a AppState,
    push: bool,
) -> ThreadParts<'a> {
    let chat = state.chats.foreground();
    thread.parts(
        chat.map(|chat| chat.as_str()),
        chat.and_then(|chat| state.chats.state(chat)),
        push,
    )
}

impl AppStateHolder {
    /// Forgets the `(chat, revision)` of the last index a push carried: called
    /// when that slice failed to emit, so the next push carries the index again
    /// (stream-perf S3).
    pub(crate) fn forget_user_index_sent(&self) {
        lock(&self.thread).sent = None;
    }

    /// Draws the session's rows around one message the user sent (S4).
    ///
    /// `None` - and no window, exactly as before - for a chat that is not the
    /// foreground one, for a chat this run has no state for, and for an id the
    /// session's rows do not hold: an id that names no row selects nothing, the rule
    /// every intent that names a thing follows.
    pub(super) fn show_thread_at(&self, state: &AppState, chat_id: &str, message_id: &str) {
        let chat = crate::intent::chat_for(state, chat_id);
        if state.chats.foreground() != Some(&chat) {
            return;
        }
        let Some(window) = state
            .chats
            .state(&chat)
            .and_then(|thread| ThreadWindow::open(chat.as_str(), thread, message_id))
        else {
            return;
        };
        lock(&self.thread).window = Some(window);
    }

    /// Draws the tail again (S4), for the chat it names: a chat change is not this,
    /// so a window that belongs to another chat is left to the change that closes
    /// it.
    pub(super) fn show_thread_latest(&self, state: &AppState, chat_id: &str) {
        let chat = crate::intent::chat_for(state, chat_id);
        if state.chats.foreground() != Some(&chat) {
            return;
        }
        lock(&self.thread).window = None;
    }

    /// Drops the open window with the chat change that ended it (S6: a chat change
    /// starts at the bottom). Called by the fold that moved the foreground chat.
    pub(super) fn forget_thread_window(&self) {
        lock(&self.thread).window = None;
    }
}

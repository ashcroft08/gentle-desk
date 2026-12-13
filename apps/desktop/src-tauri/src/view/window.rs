//! A window of the session's rows around one message the user sent
//! (thread-navigation T1, S4).
//!
//! A message outside the drawn tail has no row in the web side, so jumping to it
//! cannot be a scroll: the shell cuts the session's own rows around that id and
//! the thread draws THEM instead of the tail. Two properties of the artboard's
//! stated cost live here and nowhere else:
//!
//! - the rows are FROZEN when the window opens. A turn streaming while the reader
//!   is in history keeps growing the session, and its deltas are not drawn into
//!   the window: the reader reads what they asked for, and gets the rest on the
//!   way back to the tail (`ShowThreadLatest`);
//! - the window keeps the same row cap the tail does ([`MESSAGES_PUSHED`]), with
//!   the message it was opened at a third of the way down, so the rows BEFORE it -
//!   the point of jumping into history - fill the frame.

use gentle_core::chat::{ChatItem, ChatState};

use crate::contract::ThreadWindowView;
use crate::view::MESSAGES_PUSHED;

/// Rows the window keeps above the message it is opened at: the top third of the
/// window, which is where the artboard draws the landed message.
pub(crate) const LEAD: usize = MESSAGES_PUSHED / 3;

/// The rows a window draws, frozen, with the slice of the session they are and the
/// chat they belong to.
#[derive(Debug)]
pub(crate) struct ThreadWindow {
    /// The chat whose thread draws this window: a window of another chat is never
    /// drawn on this one.
    pub(crate) chat: String,
    /// The message the window was opened at, which the artboard rings.
    pub(crate) at: String,
    /// The first row of the window, 0-based, inclusive, in the session's rows.
    pub(crate) first_row: u32,
    /// The last row of the window, 0-based, inclusive.
    pub(crate) last_row: u32,
    rows: Vec<ChatItem>,
}

impl ThreadWindow {
    /// The window around the row `at` occupies, `None` for a session that holds no
    /// row with that id: an id this chat's session does not name selects nothing,
    /// like every other id the web side sends back.
    pub(crate) fn open(chat: &str, thread: &ChatState, at: &str) -> Option<Self> {
        let found = thread.items.iter().position(|item| item.id() == at)?;
        let first = found.saturating_sub(LEAD);
        let end = (first + MESSAGES_PUSHED).min(thread.items.len());
        // `found` is inside `[first, end)`: the window always holds the row it was
        // opened at, and it is never empty.
        let rows = thread.items[first..end].to_vec();
        Some(Self {
            chat: chat.to_owned(),
            at: at.to_owned(),
            first_row: usize_row(first),
            last_row: usize_row(end - 1),
            rows,
        })
    }

    /// The frozen rows the thread draws, oldest first.
    pub(crate) fn rows(&self) -> &[ChatItem] {
        &self.rows
    }

    /// The slice the web side receives: where the window is, never its rows - those
    /// travel in the thread's own two lists.
    pub(crate) fn view(&self) -> ThreadWindowView {
        ThreadWindowView {
            at: self.at.clone(),
            first_row: self.first_row,
            last_row: self.last_row,
        }
    }
}

/// A row index on the wire, where a count is a `u32`.
fn usize_row(row: usize) -> u32 {
    u32::try_from(row).unwrap_or(u32::MAX)
}

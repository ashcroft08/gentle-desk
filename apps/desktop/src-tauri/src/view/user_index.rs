//! The user-message index the thread's rail draws (thread-navigation T1, S2).
//!
//! The web side never holds the whole conversation: [`ViewState::items`] is the
//! tail ([`MESSAGES_PUSHED`](crate::view::MESSAGES_PUSHED)), so a rail of every
//! message the user sent cannot be measured from the DOM. What travels instead is
//! this index - one entry per user message of the SESSION, all of them, whether
//! or not they are drawn - and the two integers the artboard approved
//! (`design/thread-navigation/01-thread-navigation.html`, notes L2/L3): each
//! entry's `row` in the very row sequence the thread draws (messages, reasoning
//! blocks and tool calls) and the session's total `rows`, so a tick lands in the
//! part of the session it belongs to even when its row is not loaded.
//!
//! Three costs are bounded here and nowhere else: the first line (never the whole
//! text), the rebuild, and the push. The whole index is rebuilt only when the
//! user's own messages changed - a delta of a running reply appends no row and no
//! entry - so the walk of a long session is paid per message, not per frame; and
//! every change bumps its `revision`, so the push omits the index while it is
//! unchanged (stream-perf S3).

use gentle_core::chat::{ChatItem, ChatRole, ChatState};

use crate::contract::{UserIndexEntryView, UserIndexView};

/// The most characters of one message's first line the index carries.
///
/// The rail never shows the message: the artboard's tooltip draws ONE line in a
/// 280px box (notes 2 and 5), and a line wider than that is clipped by the page
/// anyway - so 120 characters always outlive the slot they are shown in while
/// keeping the index small (400 turns are tens of KB, not the session) and
/// bounding what one pasted prompt, which may hold no line break at all, can add.
/// A line that was cut ends in `…`, so a shortened tooltip never reads as the
/// whole message.
pub const FIRST_LINE_MAX_CHARS: usize = 120;

/// The message's first line that holds something, trimmed and cut to
/// [`FIRST_LINE_MAX_CHARS`].
///
/// Empty for a text with no line at all: the thread shows no such message (the
/// reducer drops an empty row), but the rule is total rather than a panic.
pub(crate) fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    let mut cut = String::new();
    let mut rest = line.chars();
    for _ in 0..FIRST_LINE_MAX_CHARS {
        match rest.next() {
            Some(character) => cut.push(character),
            // The whole line fits: nothing was cut, so nothing says it was.
            None => return cut,
        }
    }
    if rest.next().is_some() {
        cut.push('…');
    }
    cut
}

/// The whole index of one transcript, built from every row it holds, at the
/// revision the holder assigned it.
pub(crate) fn build(thread: &ChatState, revision: u32) -> UserIndexView {
    let entries = thread
        .items
        .iter()
        .enumerate()
        .filter_map(|(row, item)| match item {
            ChatItem::Text(message) if message.role == ChatRole::User => Some(UserIndexEntryView {
                id: message.id.clone(),
                first_line: first_line(&message.text),
                row: row_of(row),
            }),
            ChatItem::Text(_) | ChatItem::Thinking { .. } | ChatItem::Tool { .. } => None,
        })
        .collect();
    UserIndexView {
        entries,
        rows: total_rows(thread),
        revision,
    }
}

/// The index of the ONE chat on screen, kept between pushes.
///
/// The push is built on every child event, deltas included (one event per stream
/// chunk), so rebuilding the index each time would walk a long session's rows and
/// re-read every user message for a slice that did not change. What is kept here
/// is the last index with the transcript length it was validated at
/// ([`Built::holds`]); a delta, a reasoning block or a tool call only moves the
/// SCALE, and only a change of the user's own rows rebuilds the entries.
#[derive(Debug, Default)]
pub(crate) struct UserIndex {
    built: Option<Built>,
    /// The next revision to stamp on a new or changed index. Wraps past u32::MAX,
    /// skipping zero so the first revision is always 1 and no fresh index looks
    /// like the unset default.
    next_revision: u32,
}

#[derive(Debug)]
struct Built {
    /// The chat the entries belong to: a cache of another chat is never drawn
    /// (the foreground gate is `view_state`'s, this is what keeps it honest).
    chat: String,
    /// The transcript length the entries were last validated at.
    rows: usize,
    index: UserIndexView,
}

impl UserIndex {
    /// Brings the index up to date with `thread`, and answers whether the entries
    /// had to be REBUILT from it.
    pub(crate) fn refresh(&mut self, chat: &str, thread: &ChatState) -> bool {
        let holds = self
            .built
            .as_ref()
            .is_some_and(|built| built.holds(chat, thread));
        if holds {
            let rows = thread.items.len();
            let old_rows = self.built.as_ref().expect("holds means built").rows;
            if rows != old_rows {
                // Rows were appended and none of them is the user's: the
                // entries stand as they are and only the scale moved - which is
                // still a changed index, so its revision moves too.
                let revision = self.bump_revision();
                let built = self.built.as_mut().expect("holds means built");
                built.rows = rows;
                built.index.rows = total_rows(thread);
                built.index.revision = revision;
            }
            return false;
        }
        let revision = self.bump_revision();
        self.built = Some(Built {
            chat: chat.to_owned(),
            rows: thread.items.len(),
            index: build(thread, revision),
        });
        true
    }

    /// The next revision of the index, bumping the counter.
    fn bump_revision(&mut self) -> u32 {
        self.next_revision = self.next_revision.wrapping_add(1);
        if self.next_revision == 0 {
            self.next_revision = 1;
        }
        self.next_revision
    }

    /// The index as it stands ONLY while it was built for `chat`: the defensive
    /// gate at the source, so a cache of another chat is never paired with the
    /// foreground chat's name even if `refresh` was skipped (stream-perf S3).
    pub(crate) fn view_for(&self, chat: &str) -> Option<&UserIndexView> {
        self.built
            .as_ref()
            .filter(|built| built.chat == chat)
            .map(|built| &built.index)
    }
}

impl Built {
    /// Whether the entries kept here still describe `thread`.
    ///
    /// Three things have to hold, and each of them is cheap: the same chat, a
    /// transcript that did not SHRINK (rows only ever append, unless the whole
    /// transcript is replaced), every kept entry's row still naming the message it
    /// named, and no user message among the rows appended since. The last one is
    /// what makes a newly sent message enter the index; the one before it is what
    /// catches a replacement that renumbered the rows.
    ///
    /// A replacement that keeps BOTH the length and the ids of every user row -
    /// which is what re-answering the same `get_messages` does, since those ids are
    /// assigned by position - keeps the first lines it had, and they describe the
    /// same session. NOTE: an equal-length replacement therefore KEEPS the old
    /// first lines; any future edit-in-place of a user message must bump the
    /// revision (or invalidate `built`) so the index is rebuilt.
    fn holds(&self, chat: &str, thread: &ChatState) -> bool {
        if self.chat != chat || thread.items.len() < self.rows {
            return false;
        }
        let entries_hold = self.index.entries.iter().all(|entry| {
            thread.items.get(entry.row as usize).map(ChatItem::id) == Some(entry.id.as_str())
        });
        entries_hold
            && thread.items[self.rows..]
                .iter()
                .all(|item| !is_user_row(item))
    }
}

/// Whether one row is a message the user sent.
fn is_user_row(item: &ChatItem) -> bool {
    matches!(item, ChatItem::Text(message) if message.role == ChatRole::User)
}

/// One row's position on the wire, where a count is a `u32`: a session of more
/// rows than that names the last representable one rather than wrapping into a
/// position that does not exist.
fn row_of(row: usize) -> u32 {
    u32::try_from(row).unwrap_or(u32::MAX)
}

/// The transcript's length on the wire, the same way.
fn total_rows(thread: &ChatState) -> u32 {
    u32::try_from(thread.items.len()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use gentle_core::chat::{ChatRole, ChatState};

    use super::UserIndex;

    /// The rule the push's cost rests on: a streaming delta reuses the entries and
    /// walks no user text, and only a message of the user's rebuilds them.
    #[test]
    fn a_delta_reuses_the_entries_and_a_user_message_rebuilds_them() {
        let mut thread = ChatState::default();
        thread.push_message(ChatRole::User, "hola".to_owned(), false);
        let mut index = UserIndex::default();
        assert!(
            index.refresh("chat", &thread),
            "the first build is a rebuild"
        );

        thread.push_message(ChatRole::Assistant, "ey".to_owned(), true);
        assert!(
            !index.refresh("chat", &thread),
            "an assistant row moves the scale only"
        );
        assert_eq!(index.view_for("chat").expect("built").rows, 2);

        thread.items[1] = gentle_core::chat::ChatItem::Text(gentle_core::chat::ChatMessage {
            id: "msg-1".to_owned(),
            role: ChatRole::Assistant,
            text: "ey, con mas texto".to_owned(),
            streaming: true,
            error: None,
        });
        assert!(!index.refresh("chat", &thread), "a delta rebuilds nothing");
        assert_eq!(index.view_for("chat").expect("built").entries.len(), 1);

        thread.push_message(ChatRole::User, "otra".to_owned(), false);
        assert!(index.refresh("chat", &thread), "the user spoke: rebuild");
        assert_eq!(index.view_for("chat").expect("built").entries.len(), 2);

        assert!(
            index.refresh("otro chat", &thread),
            "another chat is another index"
        );
    }
}

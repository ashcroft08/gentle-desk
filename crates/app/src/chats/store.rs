//! The map `ChatId -> chat`, the foreground chat, and every read and write the
//! rest of the app does on it.
//!
//! Additive on purpose: it lives next to [`AppState::chat`](crate::AppState) —
//! the single thread the one-child shell still renders — and touches nothing of
//! it. Opening a chat only moves the foreground mark: no other chat is stopped,
//! cleared or read, which is what lets a chat keep working in the background.

use std::collections::{BTreeMap, BTreeSet};

use gentle_core::chat::ChatState;

use super::activity::{activity_of, ChatActivity};
use super::{queue, ChatId};
use crate::context::ContextUsage;
use crate::state::ModelChoice;

/// Every chat the app has heard of, and the one the user is looking at.
#[derive(Debug, Clone, PartialEq)]
pub struct Chats {
    pub(crate) entries: BTreeMap<ChatId, Entry>,
    pub(crate) foreground: Option<ChatId>,
    /// Prompts waiting for a working slot or their own turn end, oldest first,
    /// across every chat (S7; composer-queued-redesign). Its state and methods
    /// live in `queue`, together with the cap.
    pub(crate) queue: Vec<queue::QueuedPrompt>,
    /// The id the next queued prompt takes; never reused within a run.
    pub(crate) next_queue_id: u32,
    /// The working cap; `0` means no cap is enforced (S7).
    pub(crate) max_working: usize,
    /// The chats this run CLOSED (`Close chat`, 0.1.14). They are gone from
    /// `entries` on purpose, and this is what keeps a leftover of the child that
    /// was stopped - a stderr line, a reply already in flight, its death - from
    /// putting the chat back: such a leftover changes nothing, while an id the app
    /// never heard of keeps today's rule (its event makes the chat exist). The
    /// distinction matters because the entry count IS `ViewState::open_chats`, the
    /// gate the Updates pane's terminal buttons read (packages-status S7): a
    /// resurrected id kept every one of them disabled on a machine with nothing
    /// open. Opening the chat again takes the id out of here.
    pub(crate) closed: BTreeSet<ChatId>,
}

/// One chat: its state, whether a finished turn is still unread, whether its
/// child is gone, whether one is being started for it, whether a prompt of its
/// own is waiting for a slot (S7), the last lines its child printed on stderr,
/// and the activity the sidebar shows for it.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Entry {
    pub(crate) state: ChatState,
    pub(crate) unread: bool,
    /// The context reading this chat's child last reported (0.1.12, S5).
    /// `None` until the chat's first `get_session_stats` reply, and it belongs
    /// to this chat alone: another chat's turn never overwrites it.
    pub(crate) context: Option<ContextUsage>,
    /// The model this chat's own child last reported (phone-access T2):
    /// `get_state`'s model, or a `set_model`'s answer, folded whichever chat
    /// the window is on. `None` until the chat's child answers, and it is this
    /// chat's alone - the desktop's chip keeps reading
    /// [`AppState::model`](crate::AppState::model) for the FOREGROUND chat.
    pub(crate) model: Option<ModelChoice>,
    /// The model list this chat's own child reported (pwa-parity S6): what the
    /// phone's model sheet offers for a chat the window is not on. Empty until
    /// the child answers `get_available_models` for this chat; the desktop's
    /// chip keeps reading the foreground-only list.
    pub(crate) models: Vec<ModelChoice>,
    /// The thinking level this chat's child reported or was last set to
    /// (pwa-parity S6): per chat like `model`, so the phone can read and change
    /// it without moving the desktop's window.
    pub(crate) thinking_level: Option<String>,
    /// The thinking levels this chat's model supports, as its own child answered
    /// `get_available_thinking_levels` (pwa-parity S6).
    pub(crate) thinking_levels: Vec<String>,
    /// Whether this chat was allocated fresh and still holds no row of its own
    /// (new-chat-hero S1, S2): the fact that keeps the rose hero on screen from
    /// opening until the first own row, even after the rekey to its session id.
    /// It belongs to the entry, so [`Chats::rekey`](super::lifecycle::Chats) carries
    /// it to the stored id, and it is dropped as soon as the thread holds a row.
    pub(crate) fresh: bool,
    /// The chat's child is getting one now: set when the chat is asked for and
    /// cleared when the child is up (or the start failed). Cleared the same way
    /// when the chat's child goes away, so it can never stick.
    pub(crate) opening: bool,
    /// The chat's child was asked for in this run (welcome-screen T4): a chat is
    /// ALLOCATED when it opens and its child starts on the composer's own ask,
    /// so the two facts are separate. Set by the ask itself (an open of a stored
    /// chat asks at once, a new chat asks when its box is focused) and dropped
    /// with the chat, so a chat that left the open set has no start behind it.
    pub(crate) started: bool,
    /// The chat's child has answered `get_messages` (chat-open-latency T1):
    /// whether its history has arrived, which is a fact emptiness cannot carry -
    /// an empty answer is an answer, and a chat that never answered and a chat
    /// that answered with nothing hold the same empty thread. The shell reads it
    /// before it paints rows read from the session FILE, because those rows may
    /// never outlive the answer that supersedes them.
    pub(crate) history_loaded: bool,
    /// The chat's child exited and was not restarted (S3). Cleared by opening or
    /// restarting the chat, which is what asks the host for a fresh child.
    pub(crate) ended: bool,
    /// The chat holds a prompt of its own waiting for a working slot (S7).
    pub(crate) queued: bool,
    /// The last [`STDERR_RING_LINES`] non-empty lines the chat's child printed
    /// on stderr, oldest first, each cut at [`STDERR_LINE_CHARS`], so a death
    /// notice can say why the child died. Bounded; a fresh child starts with a
    /// clean ring.
    pub(crate) stderr: Vec<String>,
    pub(crate) activity: ChatActivity,
}

/// How many stderr lines the ring of one chat keeps.
const STDERR_RING_LINES: usize = 3;
/// How many characters of one stderr line the ring keeps.
const STDERR_LINE_CHARS: usize = 200;

impl Entry {
    /// Re-derives the activity, clearing a finished turn the user is now
    /// looking at.
    pub(crate) fn refresh(&mut self, foreground: bool) {
        if foreground {
            self.unread = false;
        }
        self.activity = activity_of(
            &self.state,
            self.unread,
            foreground,
            self.ended,
            self.queued,
            self.opening,
        );
    }
}

/// The bounded stderr ring of each chat, so a death notice can say why the
/// child died (S3).
impl Chats {
    /// Keeps one non-empty stderr line of that chat's child, oldest last, cut
    /// at [`STDERR_LINE_CHARS`], and keeps at most the last [`STDERR_RING_LINES`]
    /// of them. It never grows unbounded.
    pub(crate) fn record_stderr(&mut self, chat: &ChatId, line: &str) {
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        // The child of a chat this run CLOSED is the one that was being stopped:
        // its last lines are not a reason to put the chat back.
        if self.is_closed(chat) {
            return;
        }
        let entry = self.entries.entry(chat.clone()).or_default();
        entry
            .stderr
            .push(line.chars().take(STDERR_LINE_CHARS).collect());
        let excess = entry.stderr.len().saturating_sub(STDERR_RING_LINES);
        entry.stderr.drain(..excess);
    }

    /// The lines that chat's child left on stderr, oldest first.
    pub(crate) fn stderr_of(&self, chat: &ChatId) -> &[String] {
        self.entries.get(chat).map_or(&[], |entry| &entry.stderr)
    }

    /// Whether this run closed that chat and has not opened it again: the child
    /// it stopped leaves nothing behind (see the field's own note).
    pub fn is_closed(&self, chat: &ChatId) -> bool {
        self.closed.contains(chat)
    }
}

impl Default for Chats {
    fn default() -> Self {
        Self {
            entries: Default::default(),
            foreground: None,
            queue: Default::default(),
            next_queue_id: 0,
            max_working: queue::DEFAULT_MAX_WORKING,
            closed: BTreeSet::new(),
        }
    }
}

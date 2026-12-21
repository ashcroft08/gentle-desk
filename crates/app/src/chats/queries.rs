//! The read-only queries on `Chats`: what the rest of the app may look at.

use gentle_core::chat::{ChatState, Dialog};

use super::activity::ChatActivity;
use super::store::Chats;
use super::ChatId;
use crate::context::ContextUsage;
use crate::state::ModelChoice;

impl Chats {
    /// The chat the user is on, if any.
    pub fn foreground(&self) -> Option<&ChatId> {
        self.foreground.as_ref()
    }

    /// Every chat the app knows, in id order.
    pub fn ids(&self) -> Vec<&ChatId> {
        self.entries.keys().collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// One chat's thread and working state.
    pub fn state(&self, chat: &ChatId) -> Option<&ChatState> {
        self.entries.get(chat).map(|entry| &entry.state)
    }

    /// What the sidebar shows for one chat.
    pub fn activity(&self, chat: &ChatId) -> Option<ChatActivity> {
        self.entries.get(chat).map(|entry| entry.activity)
    }

    /// Whether that chat's child is gone, so its composer cannot reach
    /// anything until it is restarted (S3).
    pub fn is_ended(&self, chat: &ChatId) -> bool {
        self.entries.get(chat).is_some_and(|entry| entry.ended)
    }

    /// Whether that chat is still a NEW chat with no row of its own
    /// (new-chat-hero S1, S2): its fresh mark, carried through the rekey to its
    /// session id and dropped on the first own row. `false` for a stored chat,
    /// for a chat with rows, and for a chat the app never heard of.
    pub fn is_fresh(&self, chat: &ChatId) -> bool {
        self.entries
            .get(chat)
            .is_some_and(|entry| entry.fresh && entry.state.items.is_empty())
    }

    /// Whether that chat's child has answered `get_messages`, so what its thread
    /// holds IS its history (chat-open-latency T1). `false` for a chat the app
    /// never opened.
    pub fn history_loaded(&self, chat: &ChatId) -> bool {
        self.entries
            .get(chat)
            .is_some_and(|entry| entry.history_loaded)
    }

    /// Whether a child is being started for that chat right now: it cannot take
    /// a prompt yet (composer disabled, prompt kept), like a working or queued
    /// chat.
    pub fn is_opening(&self, chat: &ChatId) -> bool {
        self.entries.get(chat).is_some_and(|entry| entry.opening)
    }

    /// Whether that chat's child was asked for already (welcome-screen T4): the
    /// lazy start fires once, so an ask for a chat this answers `true` for sends
    /// nothing at all. `false` for a chat allocated by an open that has started
    /// nothing, and for a chat the app never heard of.
    ///
    /// `pub` because a shell outside this crate counts the children a session's
    /// open would sit beside: the phone's `continue` asks the HOST's live cap
    /// whether there is room (phone-sessions S5), and a chat that was allocated but
    /// never started is in the open set with no child behind it.
    pub fn is_started(&self, chat: &ChatId) -> bool {
        self.entries.get(chat).is_some_and(|entry| entry.started)
    }

    /// Every chat whose child is gone, in id order: the chats a Restart can
    /// bring back.
    pub fn ended(&self) -> Vec<ChatId> {
        self.entries
            .iter()
            .filter(|(_, entry)| entry.ended)
            .map(|(chat, _)| chat.clone())
            .collect()
    }

    /// How many chats are running a model call right now, so the shell can
    /// consult the host's working cap before starting another one.
    pub fn working_count(&self) -> usize {
        self.entries
            .values()
            .filter(|entry| entry.state.working)
            .count()
    }

    /// Whether that chat is running a model call right now.
    ///
    /// `pub` because a shell outside this crate answers with it: the phone's stop
    /// action (phone-access T4) tells a chat that is working from one that is not,
    /// and a stop with nothing to stop is a no-op rather than a command.
    pub fn is_working(&self, chat: &ChatId) -> bool {
        self.entries
            .get(chat)
            .is_some_and(|entry| entry.state.working)
    }

    /// The dialogs waiting for an answer in one chat, oldest first. A background
    /// chat's dialog is queued here and never lost: only the user answers it.
    pub fn dialogs(&self, chat: &ChatId) -> &[Dialog] {
        self.entries
            .get(chat)
            .map_or(&[], |entry| entry.state.pending_dialogs.as_slice())
    }

    /// The context reading that chat's child last reported (0.1.12, S5), `None`
    /// for a chat that has not answered `get_session_stats` yet.
    pub fn context(&self, chat: &ChatId) -> Option<&ContextUsage> {
        self.entries
            .get(chat)
            .and_then(|entry| entry.context.as_ref())
    }

    /// The model that chat's child last reported (phone-access T2), `None` for a
    /// chat whose child has not answered `get_state` or `set_model` yet. It is
    /// that chat's own value whatever chat is on screen, so a reader of every
    /// open chat (the phone's projection) never borrows the foreground one's.
    pub fn model(&self, chat: &ChatId) -> Option<&ModelChoice> {
        self.entries
            .get(chat)
            .and_then(|entry| entry.model.as_ref())
    }

    /// The model list that chat's own child reported (pwa-parity S6): empty
    /// until it answers `get_available_models`.
    pub fn models(&self, chat: &ChatId) -> &[ModelChoice] {
        self.entries
            .get(chat)
            .map_or(&[], |entry| entry.models.as_slice())
    }

    /// That chat's thinking level: what its child reported or what a select set
    /// (pwa-parity S6). `None` is unknown, not off.
    pub fn thinking_level(&self, chat: &ChatId) -> Option<&str> {
        self.entries
            .get(chat)
            .and_then(|entry| entry.thinking_level.as_deref())
    }

    /// The thinking levels that chat's model supports (pwa-parity S6).
    pub fn thinking_levels(&self, chat: &ChatId) -> &[String] {
        self.entries
            .get(chat)
            .map_or(&[], |entry| entry.thinking_levels.as_slice())
    }

    /// Records the model list one chat's child reported (pwa-parity S6).
    pub(crate) fn set_models(&mut self, chat: &ChatId, models: Vec<ModelChoice>) {
        if let Some(entry) = self.entries.get_mut(chat) {
            entry.models = models;
        }
    }

    /// Records the thinking levels one chat's child reported (pwa-parity S6).
    pub(crate) fn set_thinking_levels(&mut self, chat: &ChatId, levels: Vec<String>) {
        if let Some(entry) = self.entries.get_mut(chat) {
            entry.thinking_levels = levels;
        }
    }

    /// Records one chat's thinking level: the optimistic value a select writes
    /// (pwa-parity S6), or what `get_state` reported; `None` rolls back to
    /// unknown when a `set_thinking_level` fails.
    pub(crate) fn set_thinking_level(&mut self, chat: &ChatId, level: Option<String>) {
        if let Some(entry) = self.entries.get_mut(chat) {
            entry.thinking_level = level;
        }
    }
}

//! The working cap and the FIFO queue of prompts that wait for a slot (S7) or
//! for their own chat's running turn to end (S3).
//!
//! composer-queued-redesign (S2): a chat may hold up to two prompts waiting;
//! they are NOT appended to the thread while they wait - the composer draws
//! them above its box and lets the user edit one back into the draft. When a
//! queued prompt is released, its user row is appended to the thread at that
//! moment and the turn is sent. Over the working cap nothing is lost and nothing
//! is refused except a third waiting prompt in one chat: it waits until a slot
//! frees or its own turn ends.

use gentle_core::rpc::RpcCommand;

use super::{ChatId, Chats};
use crate::input::ChatCommand;

/// The cap [`Chats::default`] carries before the boot input names the host's.
///
/// It reads the same constant the host's `Limits` reads, so the two cannot
/// disagree even for the frames before the boot input lands.
pub(crate) const DEFAULT_MAX_WORKING: usize = gentle_core::chat::limits::MAX_WORKING;

/// The most prompts one chat may hold waiting above the composer.
pub(crate) const MAX_PER_CHAT: usize = 2;

/// One prompt waiting for its turn: the id the page edits it by, its chat and
/// the exact text it will send.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct QueuedPrompt {
    pub id: u32,
    pub chat: ChatId,
    pub message: String,
}

/// Reads and marks on `Chats` that only the cap knows the meaning of. They live
/// here, next to the queue, so `store` stays the plain map it is.
impl Chats {
    /// Whether that chat holds a prompt waiting for a working slot (S7).
    pub fn is_queued(&self, chat: &ChatId) -> bool {
        self.queued_count(chat) > 0
    }

    /// How many prompts of `chat` are waiting.
    pub fn queued_count(&self, chat: &ChatId) -> usize {
        self.queue
            .iter()
            .filter(|prompt| &prompt.chat == chat)
            .count()
    }

    /// Whether `chat` already holds the most prompts that may wait.
    pub fn is_queue_full(&self, chat: &ChatId) -> bool {
        self.queued_count(chat) >= MAX_PER_CHAT
    }

    /// That chat's waiting prompts in FIFO order: the id and the exact text.
    pub fn queued_prompts(&self, chat: &ChatId) -> Vec<(u32, String)> {
        self.queue
            .iter()
            .filter(|prompt| &prompt.chat == chat)
            .map(|prompt| (prompt.id, prompt.message.clone()))
            .collect()
    }

    /// Marks (or clears) that chat's own waiting state from the queue itself.
    pub(crate) fn sync_queued(&mut self, chat: &ChatId) {
        let queued = self.queue.iter().any(|prompt| &prompt.chat == chat);
        let foreground = self.foreground.as_ref() == Some(chat);
        let entry = self.entries.entry(chat.clone()).or_default();
        entry.queued = queued;
        entry.refresh(foreground);
    }

    /// Takes the slot the released prompt needs right away (S7): the chat counts
    /// as working from this step on, so no other prompt reads a freed slot twice.
    pub(crate) fn mark_working(&mut self, chat: &ChatId) {
        let foreground = self.foreground.as_ref() == Some(chat);
        let entry = self.entries.entry(chat.clone()).or_default();
        entry.state.working = true;
        entry.refresh(foreground);
    }

    /// Clears the working mark because the chat cannot go on: its child is
    /// gone. Answers whether it was working, so the caller knows its slot freed.
    pub(crate) fn stop_working(&mut self, chat: &ChatId) -> bool {
        let Some(entry) = self.entries.get_mut(chat) else {
            return false;
        };
        let was = entry.state.working;
        entry.state.working = false;
        was
    }
}

/// Applies the boot's cap from the UI.
pub(crate) fn set_cap(chats: &mut Chats, cap: usize) {
    chats.max_working = cap;
}

/// Whether another prompt may start a turn under the cap.
pub(crate) fn has_room(chats: &Chats) -> bool {
    chats.max_working == 0 || chats.working_count() < chats.max_working
}

/// Places a prompt at the end of the queue and marks its chat Queued. Its user
/// message is NOT in the thread yet: it is appended when this prompt releases.
pub(crate) fn enqueue(chats: &mut Chats, chat: ChatId, message: String) -> u32 {
    let id = chats.next_queue_id.wrapping_add(1).max(1);
    chats.next_queue_id = id;
    chats.queue.push(QueuedPrompt {
        id,
        chat: chat.clone(),
        message,
    });
    chats.sync_queued(&chat);
    id
}

/// Cancels every queued prompt of `chat`, if any wait (the Abort on a Queued
/// chat). Nothing is sent: no turn was started. Answers whether there was one.
pub(crate) fn cancel(chats: &mut Chats, chat: &ChatId) -> bool {
    let before = chats.queue.len();
    chats.queue.retain(|prompt| &prompt.chat != chat);
    let removed = chats.queue.len() != before;
    if removed {
        chats.sync_queued(chat);
    }
    removed
}

/// Forgets `chat`'s queued prompts without freeing anything: an ended chat can
/// never send them (its death notice already told the user).
pub(crate) fn drop_of(chats: &mut Chats, chat: &ChatId) -> bool {
    cancel(chats, chat)
}

/// Removes one waiting prompt by its id (the edit took it back into the draft).
/// Answers its exact text when it was waiting; `None` for an id this chat does
/// not hold.
pub(crate) fn take(chats: &mut Chats, chat: &ChatId, id: u32) -> Option<String> {
    let at = chats
        .queue
        .iter()
        .position(|prompt| &prompt.chat == chat && prompt.id == id)?;
    let removed = chats.queue.remove(at);
    chats.sync_queued(chat);
    Some(removed.message)
}

/// Fills every freed slot with the oldest queued prompt whose chat can take a
/// turn right now, marking that chat Working right away, so the next reducer
/// step sees the slot as taken. A prompt queued behind its own chat's running
/// turn (S3) stays in the queue while another chat frees a slot, and follows
/// its chat's own turn end: FIFO only among prompts that are eligible now.
///
/// The prompt's user row is appended to the thread HERE, at release, never
/// while it waited above the composer.
pub(crate) fn release(chats: &mut Chats) -> Vec<ChatCommand> {
    let mut sent = Vec::new();
    while has_room(chats) {
        let Some(at) = chats
            .queue
            .iter()
            .position(|prompt| eligible(chats, &prompt.chat))
        else {
            break;
        };
        let prompt = chats.queue.remove(at);
        crate::state::push_user_message(chats.chat_mut(&prompt.chat), &prompt.message);
        chats.clear_fresh_if_rows(&prompt.chat);
        chats.mark_working(&prompt.chat);
        chats.sync_queued(&prompt.chat);
        sent.push(ChatCommand::Send {
            chat: prompt.chat,
            rpc: RpcCommand::Prompt {
                message: prompt.message,
            },
        });
    }
    sent
}

/// Whether that chat can take its queued prompt now: it is still open, its
/// child is not opening or gone, and it is not already running a turn.
fn eligible(chats: &Chats, chat: &ChatId) -> bool {
    chats
        .entries
        .get(chat)
        .is_some_and(|entry| !entry.ended && !entry.opening && !entry.state.working)
}

/// A queued prompt follows its chat: a new chat that just learned its session
/// file is still the same chat (S7).
pub(crate) fn rekeyed(chats: &mut Chats, from: &ChatId, to: ChatId) {
    for prompt in &mut chats.queue {
        if &prompt.chat == from {
            prompt.chat = to.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_default_cap_reads_the_shared_cap() {
        // Both caps must come from the same constant: the host's `Limits` and
        // this one are enforced by different crates, and a second copy of the
        // number is exactly how they drifted before.
        assert_eq!(
            super::DEFAULT_MAX_WORKING,
            gentle_core::chat::limits::MAX_WORKING
        );
    }
}

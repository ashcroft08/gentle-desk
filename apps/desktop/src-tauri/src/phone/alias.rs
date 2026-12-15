//! The bounded alias map of chat rekeys (phone-new-chat S1, L7).
//!
//! A chat allocated from the phone starts as `new-N`; when its child reports the
//! session file it opened, the app rekeys the chat to `session:<path>` (composer-
//! dock L12). The phone may still be streaming the old id or hold a draft typed on
//! the old route, so the server resolves old ids to the chat's current id for
//! snapshots and actions. The map is deliberately small and oldest-evicted: it is
//! a short grace window for an open page, never a permanent history of every chat
//! id this run ever allocated.

use std::collections::VecDeque;

/// How many old chat ids one run remembers: enough for a fleet of fresh chats a
/// phone could still be following, bounded so the map never grows with the run.
pub const MAX_REKEY_ALIASES: usize = 64;

/// Old chat id -> new chat id, in insertion order so the oldest entry is the one
/// evicted when the cap is reached.
#[derive(Debug, Default)]
pub struct Aliases {
    entries: VecDeque<(String, String)>,
}

impl Aliases {
    /// Record that `from` became `to`. A repeated `from` moves to the newest slot,
    /// and the oldest entry leaves once the cap is passed.
    pub fn record(&mut self, from: &str, to: &str) {
        if from.is_empty() || to.is_empty() || from == to {
            return;
        }
        self.entries.retain(|(old, _)| old != from);
        self.entries.push_back((from.to_owned(), to.to_owned()));
        while self.entries.len() > MAX_REKEY_ALIASES {
            self.entries.pop_front();
        }
    }

    /// The current id `id` names, following any chain of rekeys, or `id` itself
    /// when no alias names it.
    pub fn resolve(&self, id: &str) -> String {
        let mut current = id.to_owned();
        // One more step than entries guards against a cycle without a visited set.
        for _ in 0..=self.entries.len() {
            let Some((_, next)) = self.entries.iter().find(|(from, _)| from == &current) else {
                break;
            };
            if next == &current {
                break;
            }
            current = next.clone();
        }
        current
    }

    /// How many aliases are held right now, never more than [`MAX_REKEY_ALIASES`].
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no rekey has been recorded.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{Aliases, MAX_REKEY_ALIASES};

    #[test]
    fn a_rekey_resolves_directly_and_through_a_chain() {
        let mut aliases = Aliases::default();
        aliases.record("new-1", "session:/a.jsonl");
        assert_eq!(aliases.resolve("new-1"), "session:/a.jsonl");
        assert_eq!(aliases.resolve("session:/a.jsonl"), "session:/a.jsonl");
        assert_eq!(aliases.resolve("unknown"), "unknown");

        aliases.record("session:/a.jsonl", "session:/b.jsonl");
        assert_eq!(aliases.resolve("new-1"), "session:/b.jsonl");
    }

    #[test]
    fn the_alias_map_is_bounded_and_the_oldest_is_evicted() {
        let mut aliases = Aliases::default();
        for index in 0..MAX_REKEY_ALIASES {
            aliases.record(&format!("new-{index}"), &format!("session:/{index}.jsonl"));
        }
        assert_eq!(aliases.len(), MAX_REKEY_ALIASES);
        aliases.record("new-last", "session:/last.jsonl");
        assert_eq!(aliases.len(), MAX_REKEY_ALIASES);
        assert_eq!(
            aliases.resolve("new-0"),
            "new-0",
            "the oldest alias was evicted"
        );
        assert_eq!(aliases.resolve("new-1"), "session:/1.jsonl");
        assert_eq!(aliases.resolve("new-last"), "session:/last.jsonl");
    }
}

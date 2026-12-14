//! Opening a chat: reserving its slot and starting its child in the folder the
//! caller named.
//!
//! The two slow steps of the old single open still happen here - starting a
//! child and stopping the ones a cap or the idle window took out - and they still
//! happen outside the lock, so one chat's ten-second start never freezes another
//! chat's send.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use super::super::folder::refusal;
use super::super::policy::{self, Admission};
use super::super::{ChatKey, Child, HostError, Opened};
use super::state::{Slot, Tag};
use super::ChatHost;

/// Whether one open moves the host's foreground mark to the chat it opens.
///
/// The mark is what the host's own protection reads
/// ([`policy::ChatView::protected`]), so it is the chat the user is WATCHING that
/// survives the idle reap and the live cap's reaping - never the chat a phone
/// opened in the background (phone-sessions T2, S4, L3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Foreground {
    /// The desktop's open: the chat becomes the one the user is on.
    Take,
    /// A background open: the mark stays exactly where it was.
    Stay,
}

impl Foreground {
    /// Moves the mark when this open takes the foreground, and leaves it where
    /// it is when it does not.
    fn apply(self, mark: &mut Option<ChatKey>, key: &ChatKey) {
        if self == Self::Take {
            *mark = Some(key.clone());
        }
    }
}

impl ChatHost {
    /// Opens `key` in the folder of this process, which is what a caller that
    /// names no folder inherits.
    pub fn open(&self, key: ChatKey) -> Result<Opened, HostError> {
        self.open_in(key, None)
    }

    /// Opens `key` in `folder`: starts its child there if it has none, and makes
    /// it the foreground chat either way. Never stops another child, and never
    /// sends `switch_session` or `new_session` - the session goes on the command
    /// line when the child is started.
    ///
    /// The folder is the working folder of a child that is actually started: a
    /// chat that is already up keeps the folder it started in, and this call
    /// only makes it foreground. A folder that is not there, or that is a file,
    /// fails the open before anything is reserved, so the host is exactly as it
    /// was before the call.
    ///
    /// Reopening a chat whose child died starts a fresh child, in `folder`.
    pub fn open_in(&self, key: ChatKey, folder: Option<PathBuf>) -> Result<Opened, HostError> {
        self.open_with(key, folder, Foreground::Take)
    }

    /// [`ChatHost::open_in`] WITHOUT moving the foreground mark: the phone's
    /// continue, which opens a stored session as a chat in the background
    /// (phone-sessions T2, S4, L3).
    ///
    /// Everything the open itself does is the desktop's: a chat with no child (or
    /// a dead one) starts a fresh child in `folder`, a chat that is already up is
    /// only marked as touched, and room is made the same way - by reaping the
    /// idle children and, at the live cap, the least recently used unprotected
    /// one.
    ///
    /// What does NOT happen is the mark: the chat the user is looking at is the
    /// one [`policy::ChatView::protected`] protects from the reap, so a phone may
    /// never move it (L3). A chat opened this way is a chat nobody is watching,
    /// so the next open may reap it once it is idle - and a send makes it working,
    /// which protects it like any other.
    pub fn open_in_background(
        &self,
        key: ChatKey,
        folder: Option<PathBuf>,
    ) -> Result<Opened, HostError> {
        self.open_with(key, folder, Foreground::Stay)
    }

    /// The one open: `foreground` decides whether this call moves the host's
    /// foreground mark to the chat it opens, and everything else is shared, so
    /// the two entry points can never drift apart.
    fn open_with(
        &self,
        key: ChatKey,
        folder: Option<PathBuf>,
        foreground: Foreground,
    ) -> Result<Opened, HostError> {
        let now = self.clock.now();
        let mut stops: Vec<Box<dyn Child>> = Vec::new();
        let generation;
        // A folder only matters for a child that is actually started, and a
        // folder that cannot host one fails the open before the map changes.
        // Looking at the disk can be slow (a network drive that went away), so
        // it happens with the lock released: the state is read for an instant
        // and the folder is checked after. A chat that comes up in that gap
        // only means a refusal that did not strictly need to happen.
        let running = self
            .state()
            .slots
            .get(&key)
            .is_some_and(|slot| !slot.is_dead());
        if !running {
            if let Some(refused) = folder.as_deref().and_then(refusal) {
                return Err(refused);
            }
        }
        {
            let mut state = self.state();
            // A child that exited on its own leaves nothing usable behind: drop
            // it so reopening the chat is a fresh start.
            if state.slots.get(&key).is_some_and(Slot::is_dead) {
                if let Some(slot) = state.take(&key) {
                    stops.extend(slot.into_child());
                }
            }
            if let Some(slot) = state.slots.get_mut(&key) {
                slot.mark(None, now);
                let starting = slot.is_spawning();
                foreground.apply(&mut state.foreground, &key);
                // A child still starting is not a live one: a caller that would
                // write to it has to know the difference (S2, R3-existing-false-promise).
                return Ok(if starting {
                    Opened::Starting
                } else {
                    Opened::Existing
                });
            }
            // Idle background children go first: nothing is lost by stopping a
            // child the user has not touched for a long time.
            for victim in policy::reap_idle(&self.limits, &state.views(), now) {
                if let Some(slot) = state.take(&victim) {
                    stops.extend(slot.into_child());
                }
            }
            match policy::admit(&self.limits, &state.views()) {
                Ok(Admission::Open) => {}
                Ok(Admission::Reap(victim)) => {
                    if let Some(slot) = state.take(&victim) {
                        stops.extend(slot.into_child());
                    }
                }
                Err(too_many) => {
                    drop(state);
                    // The idle ones reaped above are idle whether or not this
                    // open is refused, so they still go.
                    self.stop_all(stops);
                    return Err(HostError::TooManyLive(too_many));
                }
            }
            generation = state.next_generation();
            state
                .slots
                .insert(key.clone(), Slot::spawning(generation, now));
            foreground.apply(&mut state.foreground, &key);
        }
        // Starting and stopping a child take seconds: never under the lock.
        //
        // And the clicked chat's child starts before the children that were
        // taken out are stopped: each of those graceful shutdowns can take the
        // whole grace period, and the chat the user just clicked must not sit
        // `Spawning` behind them (R4-002). The cap is exceeded by one process for
        // as long as a shutdown takes, which is the cheaper trade.
        let started = self.spawner.spawn(&key, folder.as_deref());
        self.stop_all(stops);

        let child = match started {
            Ok(child) => child,
            Err(error) => {
                let ours = self.state().drop_reservation(&key, generation);
                return if ours {
                    Err(HostError::Spawn {
                        key,
                        message: error.to_string(),
                    })
                } else {
                    Ok(Opened::Discarded) // closed while starting
                };
            }
        };

        let alive = Arc::new(AtomicBool::new(true));
        let stopped = Arc::new(AtomicBool::new(false));
        let tag: Tag = Arc::new(Mutex::new(key.clone()));
        let forwarded = {
            let mut state = self.state();
            if let Err(child) = state.adopt(
                &key,
                generation,
                child,
                Arc::clone(&alive),
                Arc::clone(&stopped),
                Arc::clone(&tag),
            ) {
                drop(state);
                // The chat was closed or reopened while its child started (S2):
                // discard the start result instead of adopting it.
                self.stop(child);
                return Ok(Opened::Discarded);
            }
            state
                .slots
                .get_mut(&key)
                .and_then(Slot::child_mut)
                .map(|child| child.take_events())
        };
        if let Some(events) = forwarded {
            // The chat's own model fallback (model-fallback T1) watches the very
            // events the app's stream carries, over this child's writer and the
            // desktop channel into it. It is built here, while the child is in
            // hand, because it needs no host to reach it.
            let watch = self.fallback_watch(&key);
            self.forward(tag, alive, stopped, events, watch);
        }
        Ok(Opened::Started)
    }
}

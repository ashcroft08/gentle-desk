//! The one ordered stream every child's events arrive on: handing it to its
//! single consumer, polling it, and the forwarder thread per child that feeds it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use gentle_core::rpc::Decoded;

use super::super::fallback::{DesktopStores, FallbackWatch};
use super::super::{TaggedEvent, Writer};
use super::state::Tag;
use super::ChatHost;
use crate::chat_host::{ChatKey, HostDesktopChannel};
use crate::process::ProcessEvent;

impl ChatHost {
    /// Hands the tagged event stream to another owner. What stays behind is a
    /// closed stream, so there is never a second consumer.
    pub fn take_events(&mut self) -> Receiver<TaggedEvent> {
        let mut guard = self.events_rx.lock().unwrap_or_else(|p| p.into_inner());
        std::mem::replace(&mut *guard, mpsc::channel().1)
    }

    /// The next tagged event, for a caller that polls instead of owning the
    /// stream.
    pub fn recv_timeout(&self, wait: Duration) -> Result<TaggedEvent, RecvTimeoutError> {
        self.events_rx
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .recv_timeout(wait)
    }

    /// The model fallback watch of one chat's child (model-fallback T1), built
    /// while the host still holds that child: the walk writes through the child's
    /// own writer and asks its stores over the desktop channel into it, so it
    /// never waits for the host's lock and never reaches another chat.
    ///
    /// `None` for a chat whose child is not live (closed while it was starting),
    /// and for a child that takes no more commands: there is nothing to switch.
    pub(super) fn fallback_watch(&self, key: &ChatKey) -> Option<Arc<FallbackWatch>> {
        let writer: Arc<dyn Writer> = {
            let state = self.state();
            let slot = state.slots.get(key)?;
            let child = match &slot.status {
                super::state::Status::Live { child, alive, .. } if alive.load(Ordering::SeqCst) => {
                    child
                }
                _ => return None,
            };
            child.writer()?
        };
        let channel = HostDesktopChannel::over_child(
            Arc::clone(&self.desktop),
            Arc::clone(&writer),
            self.spawner.interactive(),
            key.clone(),
        );
        Some(Arc::new(FallbackWatch::over_child(
            Arc::new(DesktopStores::new(channel)),
            writer,
        )))
    }

    /// Forwards one child's event stream onto the host's channel, tagging every
    /// event with its chat and saying whether its closure is one the host asked
    /// for, and clears the child's alive flag when it goes. Every decoded event
    /// is offered to the desktop hub first, and a closure answers its waiters; the
    /// app's stream itself is unchanged.
    ///
    /// A forwarder that cannot be started is not left silent: the child is
    /// marked gone and one unexpected `Closed` is published at once, so the shell
    /// offers a Restart instead of waiting forever for a chat that will never
    /// answer (R4-003).
    pub(super) fn forward(
        &self,
        tag: Tag,
        alive: Arc<AtomicBool>,
        stopped: Arc<AtomicBool>,
        events: Receiver<ProcessEvent>,
        watch: Option<Arc<FallbackWatch>>,
    ) {
        let sender = self.events_tx.clone();
        let desktop = Arc::clone(&self.desktop);
        let initial_key = tag.lock().unwrap_or_else(|p| p.into_inner()).clone();
        let watched = Arc::clone(&alive);
        let spawned = thread::Builder::new()
            .name("chat-host-events".to_owned())
            .spawn(move || {
                while let Ok(event) = events.recv() {
                    let closed = event == ProcessEvent::Closed;
                    if closed {
                        watched.store(false, Ordering::SeqCst);
                    }
                    let key = tag.lock().unwrap_or_else(|p| p.into_inner()).clone();
                    // The desktop channel watches the same frames the app gets,
                    // without taking them from it: it answers a waiting request
                    // and the frame goes on unchanged. The chat's fallback watch
                    // reads them the same way, for the same reason.
                    match &event {
                        ProcessEvent::Output(Decoded::Event(decoded)) => {
                            desktop.observe(&key, decoded);
                            if let Some(watch) = &watch {
                                watch.observe(decoded);
                            }
                        }
                        ProcessEvent::Closed => desktop.close(&key),
                        _ => {}
                    }
                    let tagged = TaggedEvent {
                        key,
                        event,
                        expected: closed && stopped.load(Ordering::SeqCst),
                    };
                    if sender.send(tagged).is_err() {
                        break; // the host is gone
                    }
                }
                watched.store(false, Ordering::SeqCst);
            });
        if spawned.is_err() {
            alive.store(false, Ordering::SeqCst);
            let _ = self.events_tx.send(TaggedEvent {
                key: initial_key,
                event: ProcessEvent::Closed,
                expected: false,
            });
        }
    }
}

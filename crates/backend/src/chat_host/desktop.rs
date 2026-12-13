//! The `/gentle:desktop` channel over this host: the answers it observes on its
//! children's events, and the channel a caller asks through.
//!
//! gentle-shell's desktop RPC (contract `gentle-shell.desktop-rpc/v1`) turns a
//! request into an ordinary Pi `prompt` and answers through an Extension UI
//! widget (`widgetKey: "gentle-desktop-rpc"`). The widget frames are control
//! traffic: the chat's reducer drops every widget that is not `gentle-agents`,
//! so they never enter the conversation.
//!
//! The host's event stream has exactly one consumer (the app's event pump), so
//! the channel cannot read it. Instead the forwarder that already tags every
//! child event offers it to [`DesktopHub`] first: the hub matches the payload's
//! `requestId` against the requests waiting for that chat, and the frame goes on
//! to the app unchanged. That is the whole of the observation - no second
//! consumer, no filter on the app's stream.
//!
//! [`HostDesktopChannel`] is the real [`DesktopChannel`]: it writes the request
//! through the existing routing (`ChatHost::send`) and waits on the hub, all
//! under one deadline that covers the write as well as the answer. Every way it
//! can fail is a typed [`ChannelReply`], so a
//! child that ignores the command degrades to today's behaviour instead of
//! breaking a chat.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use gentle_core::rpc::{
    parse_widget_payload, read_section, widget_payload, ChannelReply, DesktopChannel,
    DesktopClient, DesktopRequest, PanelMethod, PanelOutcome, PanelSnapshot, RpcEvent, UiRequest,
    WidgetPayload,
};

use super::{ChatHost, ChatKey};
use crate::chat_host::child::Writer;
/// How long one request waits for its widget answer.
///
/// gentle-shell answers a `/gentle:desktop` prompt within the same turn, so a
/// few seconds is generous; the point of the bound is that a child which does
/// not know the command costs the caller a fixed wait instead of forever.
pub const DEFAULT_DESKTOP_DEADLINE: Duration = Duration::from_secs(5);

/// The widget method the answers arrive under.
const SET_WIDGET: &str = "setWidget";

/// The requests waiting for an answer, per chat and request id.
///
/// The hub owns no child and starts nothing: it only holds the waiters the
/// channel registers and hands them the frame that correlates.
#[derive(Default)]
pub struct DesktopHub {
    waits: Mutex<Vec<Pending>>,
    /// Every waiter gets an id no earlier one had, so its removal can never
    /// drop a waiter that took its place.
    handed_out: AtomicU64,
}

/// One registered wait: who asked, with which id, and where the answer goes.
struct Pending {
    id: u64,
    key: ChatKey,
    request_id: String,
    answers: Sender<ChannelReply>,
}

impl DesktopHub {
    /// Registers a wait for `request_id` in `key`. The returned handle answers
    /// once and removes itself when dropped, so a timed-out request leaves
    /// nothing behind.
    pub(super) fn watch(self: &Arc<Self>, key: &ChatKey, request_id: &str) -> DesktopWait {
        let (answers, waiting) = mpsc::channel();
        let id = self.handed_out.fetch_add(1, Ordering::Relaxed);
        lock(&self.waits).push(Pending {
            id,
            key: key.clone(),
            request_id: request_id.to_owned(),
            answers,
        });
        DesktopWait {
            id,
            waiting,
            hub: Arc::clone(self),
        }
    }

    /// Offers one decoded event of `key`'s child. A `setWidget` frame for the
    /// desktop widget whose payload carries a request id someone is waiting for
    /// answers that waiter; every other event changes nothing here.
    ///
    /// The desk's channel now has THREE payload shapes on its wire, and they are
    /// told apart here so the channel can say which one it saw (status-panel
    /// S8):
    ///
    /// - an ANSWER to a request somebody waits for (a `kind: "response"`
    ///   envelope with a request id a waiter registered) - it answers that waiter
    ///   and nothing else;
    /// - an EVENT the child pushed on its own (`session_snapshot`,
    ///   `jobs_update`, `review_mode_changed`, ...). Events carry a `seq` and
    ///   never a request id, so they can never answer a waiter: they are carried
    ///   through to the app unchanged, where the chat's own fold
    ///   (`gentle_core::chat::fold_panel`) reads the ones it knows and takes the
    ///   rest as chrome;
    /// - a payload this contract does not model, which is nothing here.
    ///
    /// Nothing is swallowed either way: the frame goes on to the app's stream
    /// unchanged, because this hub is one observer of a stream that has exactly
    /// one consumer, and observing must never be taking.
    pub(super) fn observe(&self, key: &ChatKey, event: &RpcEvent) {
        let RpcEvent::UiRequest(UiRequest::FireAndForget { method, raw, .. }) = event else {
            return;
        };
        if method != SET_WIDGET {
            return;
        }
        let Some(payload) = widget_payload(raw) else {
            return; // a clearing frame carries no answer
        };
        let Some(parsed) = parse_widget_payload(payload) else {
            return; // a payload this contract does not model
        };
        match parsed {
            WidgetPayload::Response(response) => {
                let Some(request_id) = response.request_id else {
                    return; // `requestId: null` correlates with nothing
                };
                if let Some(pending) = self.take(key, &request_id) {
                    let _ = pending
                        .answers
                        .send(ChannelReply::Widget(payload.to_owned()));
                }
            }
            // A pushed event belongs to the channel, not to a question: it is
            // carried to the app's fold and answers nobody here.
            WidgetPayload::Event(_) => {}
        }
    }

    /// Answers every waiter of `key` with `Closed`: the child is gone, so no
    /// answer can arrive and nobody waits out a deadline for it.
    pub(super) fn close(&self, key: &ChatKey) {
        let closed = {
            let mut waits = lock(&self.waits);
            let (closed, kept): (Vec<Pending>, Vec<Pending>) =
                waits.drain(..).partition(|pending| pending.key == *key);
            *waits = kept;
            closed
        };
        for pending in closed {
            let _ = pending.answers.send(ChannelReply::Closed);
        }
    }

    fn take(&self, key: &ChatKey, request_id: &str) -> Option<Pending> {
        let mut waits = lock(&self.waits);
        let at = waits
            .iter()
            .position(|pending| pending.key == *key && pending.request_id == request_id)?;
        Some(waits.remove(at))
    }

    fn forget(&self, id: u64) {
        lock(&self.waits).retain(|pending| pending.id != id);
    }
}

/// One registered wait, as the channel holds it.
pub struct DesktopWait {
    id: u64,
    waiting: Receiver<ChannelReply>,
    hub: Arc<DesktopHub>,
}

impl DesktopWait {
    /// Waits at most `deadline` for the correlated answer.
    pub fn recv_timeout(&self, deadline: Duration) -> Result<ChannelReply, RecvTimeoutError> {
        self.waiting.recv_timeout(deadline)
    }
}

impl Drop for DesktopWait {
    fn drop(&mut self) {
        self.hub.forget(self.id);
    }
}

/// The real [`DesktopChannel`]: one chat's child, written through the host's
/// existing routing and answered by the frames the host observes.
pub struct HostDesktopChannel {
    /// The waiters every answer of this chat lands in.
    hub: Arc<DesktopHub>,
    /// How a request reaches the child: through the host, or through the
    /// child's own writer for a caller that holds no host - the host's own model
    /// fallback watch, which is built while the child is adopted.
    route: Route,
    key: ChatKey,
    deadline: Duration,
}

/// Where a request is written.
enum Route {
    /// The host's own routing: it checks that the child is alive and marks the
    /// chat as touched before the write.
    Host(Arc<ChatHost>),
    /// The child's writer, already taken while the host held it.
    Child {
        writer: Arc<dyn Writer>,
        interactive: bool,
    },
}

impl HostDesktopChannel {
    pub(super) fn new(host: Arc<ChatHost>, key: ChatKey) -> Self {
        Self {
            hub: Arc::clone(&host.desktop),
            route: Route::Host(host),
            key,
            deadline: DEFAULT_DESKTOP_DEADLINE,
        }
    }

    /// The channel over one chat's child as this caller holds it: the writer it
    /// took while the host held it, and whether the child is an interactive RPC
    /// host at all. The answers still arrive through the host's hub, which is
    /// the one place every widget frame of that chat passes.
    pub fn over_child(
        hub: Arc<DesktopHub>,
        writer: Arc<dyn Writer>,
        interactive: bool,
        key: ChatKey,
    ) -> Self {
        Self {
            hub,
            route: Route::Child {
                writer,
                interactive,
            },
            key,
            deadline: DEFAULT_DESKTOP_DEADLINE,
        }
    }

    /// Overrides how long one request waits for its answer.
    pub fn with_deadline(mut self, deadline: Duration) -> Self {
        self.deadline = deadline;
        self
    }

    /// Whether the child behind this channel serves the desktop RPC channel.
    fn interactive(&self) -> bool {
        match &self.route {
            Route::Host(host) => host.interactive(),
            Route::Child { interactive, .. } => *interactive,
        }
    }
}

impl DesktopChannel for HostDesktopChannel {
    fn exchange(&self, request: &DesktopRequest) -> ChannelReply {
        self.exchange_within(request, self.deadline)
    }

    /// The same exchange under a deadline THIS ask names (the plain reads keep
    /// [`DEFAULT_DESKTOP_DEADLINE`]; pi's `refresh` is bounded at 15 s, so the
    /// explicit check names its own bound instead of failing inside this one).
    /// The bound covers the write as well as the answer, exactly as the default
    /// does.
    fn exchange_within(&self, request: &DesktopRequest, deadline: Duration) -> ChannelReply {
        // The channel only exists for an interactive RPC host; everywhere else
        // it is inactive and nothing is written.
        if !self.interactive() {
            return ChannelReply::Inactive;
        }
        // Registered before the write, so an answer can never arrive first.
        let wait = self.hub.watch(&self.key, request.request_id());
        let started = Instant::now();
        // One deadline covers the whole exchange, the write included: a child
        // that has stopped reading its stdin parks the write inside the pipe for
        // as long as it likes, so the write runs on a thread of its own and this
        // call waits for that thread only while the deadline lasts. A write that
        // does not finish in time is abandoned - its thread ends when the pipe
        // drains or the child goes away, and it holds no lock the host needs -
        // and reported as the same timeout the wait returns, so the caller never
        // blocks past the deadline (R3-1).
        let (done, finished) = mpsc::channel();
        match &self.route {
            Route::Host(host) => {
                let host = Arc::clone(host);
                let key = self.key.clone();
                let command = request.command();
                let writer = thread::spawn(move || {
                    let _ = done.send(host.send(&key, &command).is_ok());
                });
                // Detached: the abandoned writer is not joined, so a parked
                // write can never hold the caller.
                drop(writer);
            }
            Route::Child { writer, .. } => {
                let writer = Arc::clone(writer);
                let command = request.command();
                let writing = thread::spawn(move || {
                    let _ = done.send(writer.send(&command).is_ok());
                });
                drop(writing);
            }
        }
        match finished.recv_timeout(deadline) {
            Ok(true) => {}
            Ok(false) => return ChannelReply::Closed,
            Err(RecvTimeoutError::Timeout) => return ChannelReply::Timeout,
            // The writer never gave a verdict, so nothing more arrives.
            Err(RecvTimeoutError::Disconnected) => return ChannelReply::Closed,
        }
        // Whatever the write left of the deadline is what the answer gets.
        match wait.recv_timeout(deadline.saturating_sub(started.elapsed())) {
            Ok(reply) => reply,
            Err(RecvTimeoutError::Timeout) => ChannelReply::Timeout,
            Err(RecvTimeoutError::Disconnected) => ChannelReply::Closed,
        }
    }
}

impl ChatHost {
    /// Whether this host's children run as interactive RPC hosts, which is the
    /// gate gentle-shell's desktop RPC channel is active behind.
    pub fn interactive(&self) -> bool {
        self.spawner.interactive()
    }

    /// Registers a wait for `request_id` in `key`, answered by the widget frames
    /// this host observes for that chat.
    pub fn watch_desktop(&self, key: &ChatKey, request_id: &str) -> DesktopWait {
        self.desktop.watch(key, request_id)
    }

    /// The channel into `key`'s child, with the default deadline.
    pub fn desktop_channel(self: &Arc<Self>, key: ChatKey) -> HostDesktopChannel {
        HostDesktopChannel::new(Arc::clone(self), key)
    }

    /// One status-panel read over `key`'s own child (status-panel S8): the
    /// panel carrying exactly the section `method` names, or a typed reason there
    /// is none.
    ///
    /// It is the shape a caller that only WANTS one read uses: a client of its
    /// own (so the capabilities of the child that is up now are asked once, by
    /// this call), the channel's own deadline, and no state kept anywhere. The
    /// answer is read here, unlike the panel's own refetch, which is written as a
    /// plain prompt so the answer comes back through the chat's fold.
    ///
    /// Blocking for the channel's deadline: the caller runs it off the thread
    /// that draws. A chat the host has no child for answers the channel's own
    /// reason (`Closed`), never a panic.
    pub fn read_panel(
        self: &Arc<Self>,
        key: &ChatKey,
        method: PanelMethod,
    ) -> PanelOutcome<PanelSnapshot> {
        let mut client = DesktopClient::new(self.desktop_channel(key.clone()));
        read_section(&mut client, method)
    }
}

/// A lock that survives a poisoned mutex: a thread that died holding the waits
/// must not make every later request panic.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests;

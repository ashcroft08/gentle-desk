//! The phone's live snapshots (phone-access S4, T2): what the app's own push
//! signals, what the three GET streams watch, and the bounds that keep one phone
//! from costing the window anything.
//!
//! The shape is SSE's, and it is one shape for all three routes: a full snapshot
//! per topic, never a diff and never a replay. That is what makes the client's
//! rule simple - **a reconnect is a fresh snapshot**, because a stream that is
//! closed is recovered by opening it again, not by catching up.
//!
//! Three rules hold this together:
//!
//! 1. **The app only signals.** [`Live::signal`] is a counter and a wake-up, so
//!    the thread that folds the app state never builds a snapshot and never
//!    waits for a socket. [`Live::publish_loop`] is the phone's OWN thread: it
//!    wakes on a signal, waits out [`COALESCE`] so a burst of child events costs
//!    one snapshot, and builds each subscribed topic once.
//! 2. **A snapshot is whole.** Every publication is the whole state of its topic,
//!    so a stream that misses one is not stale forever - the next one replaces it
//!    - and a duplicate is harmless.
//! 3. **A stream that falls behind is CLOSED, never buffered.** Each subscriber
//!    holds ONE slot ([`STREAM_SLOTS`]); a publish that finds it full drops the
//!    subscriber, which closes the connection. The phone reconnects and gets a
//!    fresh snapshot, which is exactly the state it would have reached by
//!    replaying what it missed.
//!
//! Nothing here reads the app state: what a topic's snapshot IS belongs to
//! [`projection`](super::projection), installed here as a [`Build`] by the
//! bridge. That is also why the publisher thread can build with no lock of this
//! module held (and must: the builder locks the app state, and the fold that
//! signals takes this module's lock after it, never inside it).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

/// How long a burst of signals collapses into one publication: at most four
/// snapshots per second per topic, which is what S4's "rate-limited" means in
/// numbers.
pub const COALESCE: Duration = Duration::from_millis(250);

/// How often the publisher looks at the server's stop flag while it waits, so
/// stopping the server ends it at once instead of at the next signal.
const WAIT_POLL: Duration = Duration::from_millis(10);

/// How many snapshots one stream may have waiting for it.
///
/// ONE, on purpose: a stream is always being written the LATEST state of its
/// topic, and a second slot would only let a client that is not reading make the
/// server hold older news it will never draw.
pub const STREAM_SLOTS: usize = 1;

/// What one stream watches.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Topic {
    /// Every chat the app has open.
    Inbox,
    /// One chat, by the id the inbox carries.
    Chat(String),
    /// One of that chat's agents, by the id its card carries.
    Agent { chat: String, agent: String },
}

/// What builds one topic's snapshot: the JSON body, or `None` when the topic
/// names nothing that exists right now (an unknown chat, a chat that was closed,
/// an agent the chat no longer lists).
///
/// Installed by the bridge, which is the only side that can read the app state.
pub type Build = Arc<dyn Fn(&Topic) -> Option<String> + Send + Sync>;

/// One snapshot, ready to write after `data: `.
#[derive(Debug, Clone)]
pub struct Published {
    /// The publication's generation. Strictly increasing, so a stream that
    /// already wrote a newer snapshot never writes an older one back - the one
    /// ordering a socket alone cannot give a reconnect.
    pub generation: u64,
    /// The serialized body.
    pub body: Arc<str>,
}

/// The hub: what the app signals, what the publisher builds, and who listens.
#[derive(Default)]
pub struct Live {
    inner: Mutex<Inner>,
    changed: Condvar,
    generation: AtomicU64,
    publishes: AtomicU64,
    dropped: AtomicU64,
}

#[derive(Default)]
struct Inner {
    /// What builds one topic's snapshot, `None` until the bridge arms it.
    build: Option<Build>,
    /// Every open stream, in subscription order.
    subscribers: Vec<Subscriber>,
    /// The id the next subscription gets.
    next_id: u64,
    /// Bumped by every signal, so the publisher can tell "nothing happened"
    /// from "something did".
    signal: u64,
}

/// One stream's place in the hub.
struct Subscriber {
    id: u64,
    topic: Topic,
    tx: SyncSender<Arc<Published>>,
}

impl Live {
    /// A hub with nothing armed and nobody listening: every run starts here, and
    /// so does every test that does not want a bridge.
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs what builds a topic's snapshot. Armed once, at startup, by the
    /// bridge; a run whose builder is missing publishes nothing at all.
    pub fn arm(&self, build: Build) {
        lock(&self.inner).build = Some(build);
    }

    /// The app's own push signalled a new state. It is a counter and a wake-up
    /// and nothing else: the folding thread never builds a snapshot here.
    pub fn signal(&self) {
        lock(&self.inner).signal += 1;
        self.changed.notify_all();
    }

    /// How many publications this hub has made, for the coalescing bound: the
    /// count is the number of snapshot passes, not of signals.
    ///
    /// A pass is counted once it has OFFERED its snapshots, so a count of N means
    /// every subscriber has already been offered pass N - a stream that was not
    /// reading has been closed by it. Counting a pass when it starts building
    /// instead lets a lagging stream take its waiting snapshot out of the one slot
    /// between the count and the offer, and be served again rather than closed.
    pub fn publishes(&self) -> u64 {
        self.publishes.load(Ordering::SeqCst)
    }

    /// How many subscribers this hub has closed because they fell behind.
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::SeqCst)
    }

    /// The snapshot of `topic` AS IT IS NOW, built off the caller's thread and
    /// with no lock of this module held.
    ///
    /// This is the snapshot-on-connect: a phone that opens a stream gets the
    /// state at that moment, not the next change.
    pub fn snapshot(&self, topic: &Topic) -> Option<Arc<Published>> {
        let build = lock(&self.inner).build.clone()?;
        self.build_now(&build, topic)
    }

    /// Whether the phone is actively viewing that chat right now: it holds an
    /// open stream on `Topic::Chat(id)` or on one of that chat's `Topic::Agent`
    /// threads. This is the live hub's own state (no read marker is guessed):
    /// the PWA opens the chat stream while the chat screen is on screen and
    /// the stream's `Drop` removes the subscriber when it navigates away or
    /// closes. Used by Web Push T4 to suppress a push the user is already
    /// looking at; nothing is pushed or recorded here.
    pub fn is_viewing_chat(&self, chat_id: &str) -> bool {
        lock(&self.inner)
            .subscribers
            .iter()
            .any(|subscriber| match &subscriber.topic {
                Topic::Chat(id) => id == chat_id,
                Topic::Agent { chat, .. } => chat == chat_id,
                Topic::Inbox => false,
            })
    }

    /// Open one stream of `topic`.
    ///
    /// The subscription is registered BEFORE the snapshot is built, so a change
    /// that lands in between is queued rather than lost; the snapshot itself is
    /// written by the caller ([`Opened::initial`]).
    pub fn open(self: &Arc<Self>, topic: &Topic) -> Opened {
        let (tx, rx) = sync_channel(STREAM_SLOTS);
        let id = {
            let mut inner = lock(&self.inner);
            let id = inner.next_id;
            inner.next_id += 1;
            inner.subscribers.push(Subscriber {
                id,
                topic: topic.clone(),
                tx,
            });
            id
        };
        let initial = self.snapshot(topic);
        let mut stream = Stream {
            live: Arc::clone(self),
            id,
            rx,
            written: None,
        };
        if let Some(initial) = &initial {
            stream.written = Some(initial.generation);
        }
        Opened { initial, stream }
    }

    /// The publisher's own thread (phone-access S4): wait for the app's signal,
    /// wait out [`COALESCE`], build what the subscribers watch, and go back to
    /// waiting. It returns when `stop` is set, which is what stopping the server
    /// does.
    pub fn publish_loop(&self, stop: &AtomicBool, coalesce: Duration) {
        let mut seen = 0u64;
        while !stop.load(Ordering::SeqCst) {
            {
                let mut inner = lock(&self.inner);
                while inner.signal == seen && !stop.load(Ordering::SeqCst) {
                    let (guard, _waited) = self
                        .changed
                        .wait_timeout(inner, WAIT_POLL)
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    inner = guard;
                }
                if stop.load(Ordering::SeqCst) {
                    return;
                }
                seen = inner.signal;
            }
            // Coalescing: the sleep sits BETWEEN two publications, so two of them
            // are always at least a window apart however fast the signals come.
            thread::sleep(coalesce);
            if stop.load(Ordering::SeqCst) {
                return;
            }
            self.publish();
        }
    }

    /// Wake the publisher, so it sees a stop flag at once instead of at the next
    /// signal. Stopping the server calls this before it joins the thread.
    pub fn wake(&self) {
        self.changed.notify_all();
    }

    /// One publication pass: every subscriber gets the state of its own topic,
    /// built ONCE per distinct topic.
    ///
    /// The pass is counted at its END, after every subscriber has been offered its
    /// snapshot, because [`Live::publishes`] is what says "that pass has already
    /// served (or closed) the streams". Counting at the start would leave the
    /// offered-and-closed part of the pass invisible to that count, so a client
    /// that drained its one slot in between would be served again instead of
    /// closed.
    fn publish(&self) {
        let (build, subscribers) = {
            let inner = lock(&self.inner);
            let Some(build) = inner.build.clone() else {
                return;
            };
            if inner.subscribers.is_empty() {
                return;
            }
            let subscribers: Vec<(u64, Topic, SyncSender<Arc<Published>>)> = inner
                .subscribers
                .iter()
                .map(|sub| (sub.id, sub.topic.clone(), sub.tx.clone()))
                .collect();
            (build, subscribers)
        };
        let mut built: HashMap<Topic, Option<Arc<Published>>> = HashMap::new();
        for (id, topic, tx) in subscribers {
            let published = built
                .entry(topic.clone())
                .or_insert_with(|| self.build_now(&build, &topic))
                .clone();
            match published {
                // The topic stopped existing (a chat that closed, an agent that
                // left the list): its stream ends, and the client's next connect
                // is the 404 that says so.
                None => self.drop_subscriber(id),
                Some(published) => {
                    if tx.try_send(published).is_err() {
                        // Full or gone: the stream is not keeping up, and this is
                        // where it is closed rather than buffered.
                        self.drop_subscriber(id);
                        self.dropped.fetch_add(1, Ordering::SeqCst);
                    }
                }
            }
        }
        self.publishes.fetch_add(1, Ordering::SeqCst);
    }

    /// Build one topic's snapshot, stamped with a fresh generation.
    fn build_now(&self, build: &Build, topic: &Topic) -> Option<Arc<Published>> {
        let body = build(topic)?;
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        Some(Arc::new(Published {
            generation,
            body: Arc::from(body),
        }))
    }

    /// Remove one subscriber. Idempotent: a pass that finds it already gone
    /// removes nothing, and the dropped sender is what closes the stream.
    fn drop_subscriber(&self, id: u64) {
        lock(&self.inner).subscribers.retain(|sub| sub.id != id);
    }
}

/// One opened stream: the snapshot to write first, and the stream itself.
pub struct Opened {
    /// The snapshot of the moment the stream was opened, `None` when the topic
    /// names nothing (the route answers 404 and no stream is served).
    pub initial: Option<Arc<Published>>,
    pub stream: Stream,
}

/// One open stream: the snapshots its route publishes, and what closes it.
pub struct Stream {
    live: Arc<Live>,
    id: u64,
    rx: Receiver<Arc<Published>>,
    /// The generation this stream last wrote (or was opened with), so a snapshot
    /// it already has is never written back.
    written: Option<u64>,
}

impl std::fmt::Debug for Live {
    /// A hub in a `Debug` context says what it is doing and nothing it holds:
    /// the builder is a closure and the subscribers are other threads'.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Live")
            .field("publishes", &self.publishes())
            .field("dropped", &self.dropped())
            .finish_non_exhaustive()
    }
}

/// What one wait of a stream answered.
#[derive(Debug)]
pub enum Next {
    /// A snapshot newer than the last one written: write it.
    Snapshot(Arc<Published>),
    /// Nothing arrived inside the wait: the caller writes its periodic tick.
    Idle,
    /// Nothing will arrive again: the stream fell behind and was closed, or the
    /// server dropped the hub. Either way the connection closes, and the client
    /// reconnects for a fresh snapshot.
    Closed,
}

impl Stream {
    /// The generation this stream last wrote, for a test that watches the
    /// ordering: a stream never writes a snapshot older than one it has.
    pub fn written(&self) -> Option<u64> {
        self.written
    }

    /// Wait up to `wait` for the next snapshot.
    pub fn next(&mut self, wait: Duration) -> Next {
        match self.rx.recv_timeout(wait) {
            Ok(published) if self.accept(&published) => Next::Snapshot(published),
            // A snapshot this stream already drew, or one older than the one it
            // was opened with: whole snapshots make it harmless to skip.
            Ok(_stale) => Next::Idle,
            Err(RecvTimeoutError::Timeout) => Next::Idle,
            Err(RecvTimeoutError::Disconnected) => Next::Closed,
        }
    }

    /// Whether `published` is newer than everything this stream has written.
    fn accept(&mut self, published: &Published) -> bool {
        if self
            .written
            .is_some_and(|written| published.generation <= written)
        {
            return false;
        }
        self.written = Some(published.generation);
        true
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.live.drop_subscriber(self.id);
    }
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// streams from working.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

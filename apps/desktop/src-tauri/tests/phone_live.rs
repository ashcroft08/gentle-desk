//! The phone's live hub (phone-access S4, T2), without a socket: the signal the
//! app's push raises, the publisher that turns it into snapshots at most four
//! times a second, the one-slot queue that CLOSES a stream that falls behind, and
//! the reconnect rule that makes a lost stream harmless.
//!
//! Nothing here starts a server or reads the app state: the builder is a counter,
//! so what is asserted is the hub's own behaviour - the part the phone's cost
//! lives in.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use gentle_desk_lib::phone::{Live, Next, Stream, Topic, COALESCE, STREAM_SLOTS};

/// How long a test waits for a condition before giving up: generous, so a loaded
/// machine is slow rather than flaky.
const PATIENCE: Duration = Duration::from_secs(5);

/// A hub whose snapshots are a counter, so two of them can never be the same.
fn counting() -> (Arc<Live>, Arc<AtomicU64>) {
    let live = Arc::new(Live::new());
    let built = Arc::new(AtomicU64::new(0));
    let counter = Arc::clone(&built);
    live.arm(Arc::new(move |_topic: &Topic| {
        let n = counter.fetch_add(1, Ordering::SeqCst);
        Some(format!("{{\"snapshot\":{n}}}"))
    }));
    (live, built)
}

/// A hub whose builder answers nothing for a topic while `gone` is set: the chat
/// that was closed under the phone's feet.
fn vanishing() -> (Arc<Live>, Arc<AtomicBool>) {
    let live = Arc::new(Live::new());
    let gone = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&gone);
    live.arm(Arc::new(move |_topic: &Topic| {
        (!flag.load(Ordering::SeqCst)).then(|| "{\"still\":true}".to_owned())
    }));
    (live, gone)
}

/// A started publisher, and the stop flag that ends it.
struct Publisher {
    stop: Arc<AtomicBool>,
    live: Arc<Live>,
    handle: Option<JoinHandle<()>>,
}

impl Publisher {
    fn start(live: &Arc<Live>, coalesce: Duration) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let handle = {
            let live = Arc::clone(live);
            let stop = Arc::clone(&stop);
            thread::spawn(move || live.publish_loop(&stop, coalesce))
        };
        Self {
            stop,
            live: Arc::clone(live),
            handle: Some(handle),
        }
    }
}

impl Drop for Publisher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.live.wake();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// One subscriber that keeps draining, the way a phone reading its screen does:
/// without it the one-slot queue would (correctly) close the stream.
fn draining(live: &Arc<Live>, topic: &Topic) -> (Arc<AtomicBool>, JoinHandle<u64>) {
    let mut stream = live.open(topic).stream;
    let stop = Arc::new(AtomicBool::new(false));
    let handle = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || {
            let mut seen = 0u64;
            while !stop.load(Ordering::SeqCst) {
                if let Next::Snapshot(_) = stream.next(Duration::from_millis(5)) {
                    seen += 1;
                }
            }
            seen
        })
    };
    (stop, handle)
}

/// A builder a test can HOLD inside one publication pass: while it is held the
/// pass has built nothing, so it has offered its snapshots to nobody yet.
struct Hold {
    /// How many times the builder has been asked, so the snapshot on connect (the
    /// first ask, made by [`Live::open`]) answers at once instead of waiting.
    asked: AtomicU64,
    /// Whether a pass that reaches the builder waits there.
    held: AtomicBool,
    /// How many passes have stopped inside the builder, so a test can tell the
    /// pass it is looking at from the one before it.
    entered: AtomicU64,
}

impl Hold {
    fn new() -> Self {
        Self {
            asked: AtomicU64::new(0),
            held: AtomicBool::new(false),
            entered: AtomicU64::new(0),
        }
    }

    /// The builder's own body: the first ask answers at once, every later one
    /// waits while the test holds it (bounded, so a failing test still ends).
    fn wait(&self) {
        if self.asked.fetch_add(1, Ordering::SeqCst) == 0 {
            return;
        }
        self.entered.fetch_add(1, Ordering::SeqCst);
        let until = Instant::now() + PATIENCE;
        while self.held.load(Ordering::SeqCst) && Instant::now() < until {
            thread::sleep(Duration::from_millis(1));
        }
    }

    fn hold(&self) {
        self.held.store(true, Ordering::SeqCst);
    }

    fn release(&self) {
        self.held.store(false, Ordering::SeqCst);
    }

    /// How many passes have reached the builder so far.
    fn entered(&self) -> u64 {
        self.entered.load(Ordering::SeqCst)
    }
}

/// A hub whose publication pass can be held inside its builder.
fn holdable() -> (Arc<Live>, Arc<Hold>) {
    let live = Arc::new(Live::new());
    let hold = Arc::new(Hold::new());
    let builder = Arc::clone(&hold);
    live.arm(Arc::new(move |_topic: &Topic| {
        builder.wait();
        Some("{\"held\":true}".to_owned())
    }));
    (live, hold)
}

/// Wait until `condition` holds, or fail with `what`: a thread that is publishing
/// is not this test's to poll deterministically, and a bound is a bound.
fn wait_for(what: &str, condition: impl Fn() -> bool) {
    let until = Instant::now() + PATIENCE;
    while Instant::now() < until {
        if condition() {
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("timed out waiting for {what}");
}

#[test]
fn a_stream_opened_here_starts_with_the_state_of_this_moment() {
    let (live, _built) = counting();

    let opened = live.open(&Topic::Inbox);
    let initial = opened.initial.expect("a stream starts with a snapshot");
    assert_eq!(&*initial.body, "{\"snapshot\":0}");
    assert_eq!(
        opened.stream.written(),
        Some(initial.generation),
        "the stream knows what it already drew"
    );
}

#[test]
fn a_reconnect_is_a_fresh_snapshot_and_not_the_one_it_missed() {
    let (live, _built) = counting();
    // One phone reads, then goes away before the next change.
    let opened = live.open(&Topic::Inbox);
    let first = opened.initial.clone().expect("a snapshot on connect");
    let _publisher = Publisher::start(&live, Duration::from_millis(10));
    let (drain, handle) = draining(&live, &Topic::Inbox);
    drop(opened.stream);

    live.signal();
    wait_for("the change to be published", || live.publishes() >= 1);

    // The phone comes back: its FIRST snapshot is the state now, not a replay.
    let again = live.open(&Topic::Inbox);
    let second = again.initial.expect("a reconnect is served");
    assert_ne!(
        &*first.body, &*second.body,
        "a reconnect gets the state it has never seen"
    );
    assert!(
        second.generation > first.generation,
        "and it is newer than the one it had"
    );

    drain.store(true, Ordering::SeqCst);
    let _ = handle.join();
}

#[test]
fn a_burst_of_changes_is_coalesced_to_at_most_four_a_second() {
    let (live, _built) = counting();
    let _publisher = Publisher::start(&live, COALESCE);
    let (drain, handle) = draining(&live, &Topic::Inbox);

    // Changes that keep arriving: one every `COALESCE / 10` for three windows.
    // A chat's events arrive far faster than a phone could draw them, and they do
    // not stop to let the publisher catch up.
    let started = Instant::now();
    let step = COALESCE / 10;
    for _ in 0..30 {
        live.signal();
        thread::sleep(step);
    }
    thread::sleep(COALESCE * 2);
    let publishes = live.publishes();
    // The windows this run really covered, not the ones it meant to: a loaded
    // machine stretches the sleeps above, and the rule is one snapshot per window
    // - so the bound is counted from the time that elapsed, never from a budget
    // the test assumed it had.
    let windows = started.elapsed().as_millis() / COALESCE.as_millis() + 1;

    drain.store(true, Ordering::SeqCst);
    let _ = handle.join();

    assert!(publishes >= 1, "a change is published at least once");
    assert!(
        publishes <= windows as u64,
        "a stream of changes costs one snapshot per window, not one per change: {publishes} publications in {windows} windows"
    );
}

#[test]
fn a_change_with_no_phone_watching_costs_nothing() {
    let (live, built) = counting();
    let _publisher = Publisher::start(&live, Duration::from_millis(10));

    for _ in 0..10 {
        live.signal();
    }
    thread::sleep(Duration::from_millis(80));

    assert_eq!(live.publishes(), 0, "nothing is published for nobody");
    assert_eq!(
        built.load(Ordering::SeqCst),
        0,
        "and no projection is built at all"
    );
}

#[test]
fn a_stream_that_falls_behind_is_closed_instead_of_buffered() {
    let (live, _built) = counting();
    let _publisher = Publisher::start(&live, Duration::from_millis(10));
    // This phone opens the stream and STOPS reading: the app keeps changing.
    let mut stream: Stream = live.open(&Topic::Inbox).stream;

    live.signal();
    wait_for("the first snapshot", || live.publishes() >= 1);
    live.signal();
    wait_for("the second snapshot", || live.publishes() >= 2);

    assert_eq!(
        STREAM_SLOTS, 1,
        "the bound this test relies on is the one the hub ships"
    );
    assert!(
        matches!(stream.next(Duration::from_secs(1)), Next::Snapshot(_)),
        "the snapshot that was waiting is still worth writing"
    );
    assert!(
        matches!(stream.next(Duration::from_secs(1)), Next::Closed),
        "and then the stream is CLOSED: a client that does not read is not served forever"
    );
    assert!(live.dropped() >= 1, "the close is counted");
}

#[test]
fn a_counted_pass_has_already_offered_its_snapshot_to_the_stream() {
    let (live, hold) = holdable();
    let _publisher = Publisher::start(&live, Duration::from_millis(10));
    // This phone opens the stream and STOPS reading, the way the test above does.
    let mut stream = live.open(&Topic::Inbox).stream;

    live.signal();
    wait_for("the first snapshot", || live.publishes() >= 1);

    // From now on a pass stops inside its builder: it has offered nothing yet, so
    // a stream that already drew its snapshot cannot have been served again.
    let before = hold.entered();
    hold.hold();
    live.signal();
    wait_for("the next pass to reach its builder", || {
        hold.entered() > before
    });
    assert_eq!(
        live.publishes(),
        1,
        "a pass is counted once its snapshot has been offered, not while it is being built"
    );
    assert_eq!(live.dropped(), 0, "and nothing has been closed yet");

    hold.release();

    // The stream never read, so the pass that was held finds its one slot full and
    // closes it. That close is the wait: it is the observable this test needs, and
    // a pass still offering cannot be mistaken for one that has.
    wait_for("the stream to be closed", || live.dropped() >= 1);
    assert!(
        matches!(stream.next(Duration::from_secs(1)), Next::Snapshot(_)),
        "the snapshot that was waiting is still worth writing"
    );
    assert!(
        matches!(stream.next(Duration::from_secs(1)), Next::Closed),
        "a stream that cannot take the next snapshot is closed"
    );
    assert!(live.dropped() >= 1, "the close is counted");
}

#[test]
fn a_topic_that_stops_existing_closes_its_stream() {
    let (live, gone) = vanishing();
    let _publisher = Publisher::start(&live, Duration::from_millis(10));
    let stream = live.open(&Topic::Chat("/sessions/a.jsonl".to_owned()));
    assert!(stream.initial.is_some(), "the chat exists for now");
    let mut stream = stream.stream;

    gone.store(true, Ordering::SeqCst);
    live.signal();
    wait_for("the chat to vanish", || live.publishes() >= 1);

    assert!(
        matches!(stream.next(Duration::from_secs(1)), Next::Closed),
        "a chat that closed ends its stream, so the reconnect gets the 404"
    );
}

#[test]
fn a_hub_with_no_builder_serves_nothing_at_all() {
    let live = Arc::new(Live::new());

    assert!(live.open(&Topic::Inbox).initial.is_none());
    assert!(live.snapshot(&Topic::Inbox).is_none());
}

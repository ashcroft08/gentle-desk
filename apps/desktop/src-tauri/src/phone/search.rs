//! Workspace code search on the phone (pwa-parity S10, T11).
//!
//! The phone searches a KNOWN workspace's folder through the desktop's own
//! search rule ([`crate::workspace_search::search_canonical`]): literal,
//! case-insensitive matches with their relative path, 1-based line and Unicode
//! character column, and a trimmed snippet, bounded by the desktop caps
//! (`MAX_MATCHES`, `MAX_FILES`, `MAX_MATCHES_PER_FILE`, `MAX_SCANNED_FILES`,
//! `MAX_FILE_BYTES`, `MAX_SNIPPET_CHARS`). What crosses to the phone is
//! [`PhoneSearchView`] - matches, count and `truncated` only - so the absolute
//! workspace path never leaves this module.
//!
//! A search walks up to 2,000 files of at most 1 MiB each, so it never runs on
//! the connection's thread: a worker does the canonicalization and the walk,
//! at most [`MAX_IN_FLIGHT`] searches run at once, and a request that arrives
//! past the bound or waits past [`SEARCH_DEADLINE`] is answered the typed
//! [`Refusal::SearchBusy`] (503) instead of pinning a connection or queueing
//! behind a slow disk. A worker that cannot be started releases its slot and
//! answers the same refusal.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use super::files;
use super::refusal::Refusal;
use crate::contract::PhoneSearchView;
use crate::workspace_search::{search_canonical, WorkspaceSearchResult};

/// How many searches may be in flight at once. One phone searches one workspace
/// at a time; a second covers a quick prefetch, and the third is answered
/// [`Refusal::SearchBusy`] rather than making the computer walk another tree.
pub const MAX_IN_FLIGHT: usize = 2;

/// How long the request thread waits for its search before it answers
/// [`Refusal::SearchBusy`]. A bounded walk is milliseconds; this keeps a hung
/// disk from pinning one of the server's connections for ever.
pub const SEARCH_DEADLINE: Duration = Duration::from_secs(10);

/// How one search's worker is started: the thread this module starts, or a
/// test's own spawner. `Err` is a worker that could not be had, answered as
/// [`Refusal::SearchBusy`].
pub type SpawnWorker = Arc<dyn Fn(Box<dyn FnOnce() + Send>) -> std::io::Result<()> + Send + Sync>;

/// The search cell of one run: the permit bound, the deadline and the worker
/// seam. It holds no app state: a workspace's canonical folder is the only input
/// after the router resolved the opaque id.
pub struct Search {
    spawn: Mutex<Option<SpawnWorker>>,
    in_flight: AtomicUsize,
    deadline: Duration,
}

impl Default for Search {
    fn default() -> Self {
        Self {
            spawn: Mutex::new(None),
            in_flight: AtomicUsize::new(0),
            deadline: SEARCH_DEADLINE,
        }
    }
}

/// One search in flight. Releasing it is dropping it, on whichever thread
/// finishes the search - a request that timed out never gives the slot back
/// early, because the worker still holds the walk.
struct Permit {
    search: Arc<Search>,
    released: AtomicBool,
}

impl Permit {
    /// The slot, claimed on the request thread BEFORE a worker is started, so a
    /// flood of requests is answered by the bound rather than by a thread per
    /// request.
    fn claim(search: &Arc<Search>) -> Option<Self> {
        let mut held = search.in_flight.load(Ordering::SeqCst);
        loop {
            if held >= MAX_IN_FLIGHT {
                return None;
            }
            match search.in_flight.compare_exchange(
                held,
                held + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => {
                    return Some(Self {
                        search: Arc::clone(search),
                        released: AtomicBool::new(false),
                    })
                }
                Err(now) => held = now,
            }
        }
    }

    /// Gives the slot back, once. A second call is answered by the flag, so the
    /// two owners of one permit can never take the count below what they claimed.
    fn release(&self) {
        if !self.released.swap(true, Ordering::SeqCst) {
            self.search.in_flight.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        self.release();
    }
}

/// What one worker answered, before it becomes a body or a refusal.
enum Outcome {
    /// The desktop rule ran on a canonical workspace root.
    Ready(WorkspaceSearchResult),
    /// The workspace folder is gone or is no longer a folder: the same bare 404
    /// an unknown workspace is.
    Missing,
    /// No worker could be had, or none answered inside the deadline.
    Busy,
}

impl Search {
    /// A cell with no worker seam installed: searches run on this module's own
    /// worker thread.
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs how a search's worker is started, for a test that needs the
    /// failure a machine out of threads gives or a deadline made observable.
    pub fn arm_spawn(&self, spawn: SpawnWorker) {
        *lock(&self.spawn) = Some(spawn);
    }

    /// How many searches this cell has in flight right now: what the bound is
    /// made of, and what a test watches to see it hold.
    pub fn in_flight(&self) -> usize {
        self.in_flight.load(Ordering::SeqCst)
    }

    /// The JSON body of `GET api/search`: the desktop search result projected
    /// without any absolute path, or the refusal that stopped it.
    ///
    /// `folder` is the workspace's folder as the app knows it; the worker
    /// canonicalizes it and runs the desktop core there. Nothing of the
    /// filesystem is touched on the request thread: this thread only waits.
    pub fn search(self: &Arc<Self>, folder: &str, query: &str) -> Result<String, Refusal> {
        let Some(permit) = Permit::claim(self) else {
            return Err(Refusal::SearchBusy);
        };
        let outcome = self.search_on_worker(folder.to_owned(), query.to_owned(), permit);
        let result = match outcome {
            Outcome::Ready(result) => result,
            Outcome::Missing => return Err(Refusal::Workspace),
            Outcome::Busy => return Err(Refusal::SearchBusy),
        };
        let view = PhoneSearchView {
            matches: result.matches,
            count: result.count,
            truncated: result.truncated,
        };
        serde_json::to_string(&view).map_err(|_| Refusal::SearchBusy)
    }

    /// Runs one search on a worker thread and waits [`SEARCH_DEADLINE`] for it.
    /// The permit travels with the worker: a request that stops waiting does not
    /// hand the slot back while the walk is still running - and a worker that
    /// never starts gives the slot back in that branch, answering the bound's
    /// own refusal.
    fn search_on_worker(
        self: &Arc<Self>,
        folder: String,
        query: String,
        permit: Permit,
    ) -> Outcome {
        let (tx, rx) = sync_channel(1);
        // The permit travels as a shared guard: the request thread keeps its own
        // copy until it knows whether a worker runs, and the worker's copy is
        // what holds the slot while the tree is walked.
        let permit = Arc::new(permit);
        let held = Arc::clone(&permit);
        let work: Box<dyn FnOnce() + Send> = Box::new(move || {
            let _permit = held;
            let _ = tx.send(run(&folder, &query));
        });
        let spawned = match lock(&self.spawn).clone() {
            Some(spawn) => spawn(work),
            None => std::thread::Builder::new()
                .name("phone-workspace-search".to_owned())
                .spawn(work)
                .map(|_worker| ()),
        };
        if spawned.is_err() {
            // The worker never started, so nothing was walked and nothing is
            // being waited for: the slot goes back HERE, in this branch. `release`
            // is idempotent, so a closure that was dropped has already said the
            // same thing.
            permit.release();
            return Outcome::Busy;
        }
        // A worker is searching: its own copy owns the slot until it is done, and
        // this thread's copy is handed over here.
        drop(permit);
        match rx.recv_timeout(self.deadline) {
            Ok(outcome) => outcome,
            // A deadline or a worker that died before answering is not "no
            // matches": nothing of the walk became a result, so it is the busy
            // refusal.
            Err(RecvTimeoutError::Timeout) | Err(RecvTimeoutError::Disconnected) => Outcome::Busy,
        }
    }
}

/// One search as the worker runs it: canonicalize the known folder first so the
/// desktop core holds a canonical root, then walk it. A folder that disappeared
/// is `Missing`, never an empty successful result.
fn run(folder: &str, query: &str) -> Outcome {
    let Some(root) = files::canonical_dir(folder) else {
        return Outcome::Missing;
    };
    Outcome::Ready(search_canonical(&root, query))
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// phone from searching another workspace.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Condvar;

    type HeldWork = Box<dyn FnOnce() + Send>;

    /// A gate a test's workers wait on, so the in-flight bound is observed while
    /// the searches are really held.
    #[derive(Default)]
    struct Gate {
        state: Mutex<bool>,
        ready: Condvar,
    }

    impl Gate {
        fn wait(&self) {
            let mut open = lock(&self.state);
            while !*open {
                open = self.ready.wait(open).expect("the gate");
            }
        }

        fn open(&self) {
            *lock(&self.state) = true;
            self.ready.notify_all();
        }
    }

    fn held_cell() -> (Arc<Search>, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        std::fs::create_dir_all(dir.path()).unwrap();
        std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();
        (Arc::new(Search::new()), dir)
    }

    fn until(what: &str, mut check: impl FnMut() -> bool) {
        for _ in 0..500 {
            if check() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out waiting for {what}");
    }

    #[test]
    fn at_most_two_searches_run_and_the_third_is_answered_busy() {
        let (search, dir) = held_cell();
        let folder = dir.path().to_string_lossy().into_owned();
        let gate = Arc::new(Gate::default());
        let waited = Arc::clone(&gate);
        search.arm_spawn(Arc::new(move |work| {
            let waited = Arc::clone(&waited);
            std::thread::Builder::new()
                .spawn(move || {
                    waited.wait();
                    work();
                })
                .map(|_worker| ())
        }));
        let first = {
            let search = Arc::clone(&search);
            let folder = folder.clone();
            std::thread::spawn(move || search.search(&folder, "needle"))
        };
        let second = {
            let search = Arc::clone(&search);
            let folder = folder.clone();
            std::thread::spawn(move || search.search(&folder, "needle"))
        };
        until("two searches in flight", || search.in_flight() == 2);

        let refused = search.search(&folder, "needle").unwrap_err();
        assert_eq!(refused, Refusal::SearchBusy);
        assert_eq!(refused.status(), 503);
        assert_eq!(search.in_flight(), MAX_IN_FLIGHT, "no third slot");

        gate.open();
        let first = first.join().expect("the first search").expect("body");
        let second = second.join().expect("the second search").expect("body");
        assert!(first.contains("\"needle\"") || first.contains("a.txt"));
        assert!(second.contains("a.txt"));
        until("the slots come back", || search.in_flight() == 0);
        let again = search
            .search(&folder, "needle")
            .expect("the bound releases");
        assert!(again.contains("a.txt"));
        until("the last slot comes back", || search.in_flight() == 0);
    }

    #[test]
    fn a_worker_that_dies_before_answering_answers_busy_and_releases_its_slot() {
        let (search, dir) = held_cell();
        let folder = dir.path().to_string_lossy().into_owned();
        search.arm_spawn(Arc::new(|work| {
            std::thread::Builder::new()
                .spawn(move || drop(work))
                .map(|_| ())
        }));
        let error = search.search(&folder, "needle").unwrap_err();
        assert_eq!(error, Refusal::SearchBusy);
        assert_eq!(error.status(), 503);
        until("the slot comes back", || search.in_flight() == 0);
    }

    #[test]
    fn a_worker_that_cannot_start_gives_its_slot_back_and_answers_busy() {
        let (search, dir) = held_cell();
        let folder = dir.path().to_string_lossy().into_owned();
        search.arm_spawn(Arc::new(|_work| {
            Err(std::io::Error::other("no thread to be had"))
        }));
        for _ in 0..(MAX_IN_FLIGHT + 3) {
            let error = search.search(&folder, "needle").unwrap_err();
            assert_eq!(error, Refusal::SearchBusy);
            assert_eq!(error.status(), 503);
            assert_eq!(search.in_flight(), 0, "the slot came back");
        }
        search.arm_spawn(Arc::new(|work| {
            std::thread::Builder::new().spawn(work).map(|_worker| ())
        }));
        assert!(search.search(&folder, "needle").is_ok());
        until("the slot comes back", || search.in_flight() == 0);
    }

    #[test]
    fn a_search_past_the_deadline_is_busy_and_nothing_is_returned_as_success() {
        let (search, dir) = held_cell();
        let folder = dir.path().to_string_lossy().into_owned();
        let cell = Arc::new(Search {
            spawn: Mutex::new(None),
            in_flight: AtomicUsize::new(0),
            deadline: Duration::from_millis(20),
        });
        let held: Arc<Mutex<Vec<HeldWork>>> = Arc::new(Mutex::new(Vec::new()));
        let keep = Arc::clone(&held);
        cell.arm_spawn(Arc::new(move |work| {
            keep.lock().expect("the held workers").push(work);
            Ok(())
        }));
        let error = cell.search(&folder, "needle").unwrap_err();
        assert_eq!(error, Refusal::SearchBusy);
        assert_eq!(error.status(), 503);
        assert_eq!(cell.in_flight(), 1, "the worker still holds the slot");
        held.lock().expect("the held workers").clear();
        until("the slot comes back", || cell.in_flight() == 0);
        // The earlier cell is untouched by the deadline test.
        assert_eq!(search.in_flight(), 0);
    }

    #[test]
    fn a_missing_folder_is_not_an_empty_success() {
        let (search, dir) = held_cell();
        let missing = dir.path().join("gone");
        let error = search
            .search(&missing.to_string_lossy(), "needle")
            .unwrap_err();
        assert_eq!(error, Refusal::Workspace);
        assert_eq!(error.status(), 404);
        until("the slot comes back", || search.in_flight() == 0);
    }
}

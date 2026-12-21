//! Saved sessions on the phone (phone-sessions S1, S2, S3): the list of the
//! stored sessions the app does NOT hold open, and the READ-ONLY transcript of
//! one of them.
//!
//! Three rules hold this module together.
//!
//! 1. **The phone never sees or sends a path.** A row carries an opaque id, and
//!    the id is resolved by the app's own session index - never by the boundary.
//!    This module issues one random [`ID_HEX_LEN`]-character name per session
//!    path ([`super::prefix::fresh_prefix`]'s CSPRNG, the same source the bridge's
//!    secret uses), keeps both directions of the mapping for the life of the run,
//!    and prunes it to the sessions the index still holds on every list. The
//!    router refuses an id that is not shaped like one of them
//!    ([`id_shaped`]) before this module is reached at all; an id this run never
//!    issued, or one whose session left the index (it was opened on the computer,
//!    or deleted), is the bare 404 an unknown topic is - and NOTHING is touched
//!    to answer it: no `stat`, no open, no read.
//! 2. **A read happens off the request thread.** The path is confined
//!    ([`confined`]) and then read and parsed on a worker of its own, never on
//!    the connection's thread; at most [`MAX_IN_FLIGHT`] reads run at once, and a
//!    request that arrives past the bound is answered the distinct
//!    [`Refusal::ReadBusy`] (503) instead of queueing behind them. A worker that
//!    cannot even be STARTED is answered the same refusal, and the slot it claimed
//!    goes back in that branch: an app out of threads is unable to read, which is
//!    not a fact about the file. What one read found is kept for the file it was
//!    read from - keyed by path, mtime and size - so a phone that taps the same row
//!    twice parses it once; what is kept is the CUT page the phone draws
//!    ([`Page`]), so [`MAX_CACHED`] cached files cost [`MAX_CACHED`] screens and
//!    never [`MAX_CACHED`] whole sessions.
//! 3. **Nothing is guessed, and no file is too large to read.** The transcript is
//!    read BACKWARDS from the end of the file, one page of [`THREAD_ITEMS`]
//!    messages at a time (`pwa-parity S4`), whichever page `before` asks for, so a
//!    session of any size is read in parts on the phone. A file that is missing
//!    or unreadable answers [`Read::Unreadable`] rather than an empty thread that
//!    would read as "this session said nothing".
//!
//! What confinement can and cannot say. It is decided by the path's SPELLING and
//! then by its RESOLUTION, both before the file is opened, and the handle that
//! open produces is the only thing measured and read ([`Files::open`]) - so the cap
//! and the transcript always speak of one instance, and a file swapped after the
//! check is answered as the one file it is instead of as two. What no path rule can
//! say is whether that instance is a file OF THIS STORE: a hardlink inside the store
//! carries the store's spelling and the store's resolution while its content lives
//! wherever it was made. That residual is accepted, as it always has been - a
//! same-user local process can already read the prefix file and the whole store
//! (`odd/tasks/phone-access.md` L9) - and it is stated here because a reader must not
//! believe this module identifies a file: it confines a PATH.
//!
//! What travels is bounded in every dimension it can grow in: [`MAX_SAVED`] rows,
//! one random id per row, the sidebar's own 32-character title (the app cuts it
//! when it hands the row over, `sessions::view::row_title`), the workspace LABEL
//! and never its path, `THREAD_ITEMS` tail rows, and [`MAX_ITEM_CHARS`] of any one
//! row's text.
//!
//! The app's state is not read here: what the app has saved, and whether a
//! session is still the list's, arrives through the two closures the bridge arms
//! ([`Saved::arm_index`], [`Saved::arm_files`]), exactly as the phone's live
//! snapshots arrive through the hub's builder. A run with nothing armed answers
//! [`Refusal::SavedUnavailable`] rather than an empty list that would read as "you
//! have no saved sessions".

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, UNIX_EPOCH};

use gentle_core::chat::{message_from_session_line, ChatItem, ChatMessage, PROVISIONAL_PREFIX};
use gentle_core::i18n::Language;
use gentle_runtime::clock::now_ms;
use gentle_runtime::text::truncate;

use super::appearance;
use super::prefix::{fresh_prefix, PREFIX_LEN};
use super::projection::{narrow, THREAD_ITEMS};
use super::refusal::Refusal;
use super::workspace;
use crate::contract::{
    ChatItemView, PhoneSavedChatView, PhoneSavedThreadView, PhoneSavedView,
    PhoneTranscriptStateView, PhoneWorkspaceView, MAX_PHONE_WORKSPACES, MAX_SAVED,
};
use crate::images::Images;
use crate::view;

/// How many hex characters an id is: one [`fresh_prefix`], the same CSPRNG hex
/// the bridge's own secret is written in. A name the phone can neither guess nor
/// turn into a path.
pub const ID_HEX_LEN: usize = PREFIX_LEN;

/// How many reads may be in flight at once (phone-sessions S2). One phone taps
/// one row at a time; a second is the prefetch a screen does, and the third is a
/// request that answers [`Refusal::ReadBusy`] rather than making the window pay
/// for it.
pub const MAX_IN_FLIGHT: usize = 2;

/// How many read results are kept, newest first. A phone that goes back and forth
/// between two rows costs one parse each; a third row evicts the oldest.
pub const MAX_CACHED: usize = 4;

/// How many characters of one text row a transcript carries.
///
/// The open chat's thread carries a message whole because the reducer holds ONE
/// turn at a time and bounds what a child may make it keep. A stored session's
/// file has no such bound - one line of it can be megabytes - so every row is cut
/// here, and the response of a whole screen stays a few hundred kilobytes at
/// worst.
pub const MAX_ITEM_CHARS: usize = 2000;

/// How long the request thread waits for its read before it answers
/// [`Refusal::ReadBusy`]. A read of a file inside the cap is milliseconds; this is
/// what keeps a hung disk from pinning one of the server's connections for ever.
pub const READ_DEADLINE: Duration = Duration::from_secs(10);

/// One stored session as the bridge hands it over: never the wire shape, and the
/// only struct on this side that carries a PATH.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedSession {
    /// The session file, as the app's index spells it.
    pub path: String,
    /// The title the sidebar row draws (already cut by the app's own rule).
    pub title: String,
    /// The workspace LABEL the sidebar draws for the session's folder (the
    /// runtime's own naming rule, already written without a separator), `None`
    /// for a session whose folder has no name to show.
    pub workspace: Option<String>,
    /// The workspace KEY the app groups by, `None` for the same sessions: what
    /// the opaque id and the filter are computed from, and what never travels.
    pub workspace_key: Option<String>,
    /// When the file last moved, by the index's clock.
    pub modified_ms: u64,
    /// How many messages the session holds, by the index's count.
    pub message_count: u32,
}

/// What the app answers when the phone asks what it has saved: the stored
/// sessions it does NOT hold open, and the language its own chrome is worded in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedIndexView {
    pub sessions: Vec<SavedSession>,
    pub language: Language,
}

/// What one save-list read asks the app: the bridge's own snapshot of the
/// session index (open chats excluded), and nothing else.
pub type SavedIndex = Arc<dyn Fn() -> SavedIndexView + Send + Sync>;

/// One reader of this run: the seam that OPENS a session file and the store a path
/// must stay inside. Cloned per read, so a read never holds a lock of the app's.
///
/// The seam hands over the HANDLE and never the text: one open is what lets the cap
/// and the transcript speak about the same file, which is the whole of T1's
/// hardening ([`FileOpen`]).
#[derive(Clone)]
pub struct Files {
    pub open: FileOpen,
    pub store: PathBuf,
}

/// Opens one session file: the file itself, `None` for a path that is not there,
/// and the seam's own message for one that is there and cannot be opened.
///
/// A HANDLE and not a path to be read afterwards on purpose: a reader given a path
/// resolves it again, and the file it reads need not be the one the confinement
/// check and the cap spoke about.
pub type FileOpen = Arc<dyn Fn(&Path) -> Result<Option<std::fs::File>, String> + Send + Sync>;

/// Where the reader of this run comes from, asked once per read: a run whose
/// session-file seam is not armed (no home resolved) answers none, and nothing is
/// read.
pub type SavedFiles = Arc<dyn Fn() -> Option<Files> + Send + Sync>;

/// How one read's worker is started: the thread this module starts, or a test's
/// refusal to start one. `Err` is a worker that could not be had, which the read
/// answers as [`Refusal::ReadBusy`] - the app being unable to read is not a fact
/// about the file.
pub type SpawnWorker = Arc<dyn Fn(Box<dyn FnOnce() + Send>) -> std::io::Result<()> + Send + Sync>;

/// The saved-session cell of one run: the app's own index behind two closures,
/// the opaque names it issued, the bound on reads in flight, and their cache.
#[derive(Default)]
pub struct Saved {
    index: Mutex<Option<SavedIndex>>,
    files: Mutex<Option<SavedFiles>>,
    spawn: Mutex<Option<SpawnWorker>>,
    ids: Mutex<Ids>,
    in_flight: AtomicUsize,
    cache: Mutex<Cache>,
}

/// The names this run issued, both ways, so a tap resolves in one lookup and the
/// list never hands out a second name for a session it already named.
#[derive(Default)]
struct Ids {
    by_path: HashMap<String, String>,
    by_id: HashMap<String, String>,
}

/// What one read of a session file answered, before it becomes a state.
#[derive(Debug)]
enum Read {
    /// One page of the thread, and whether older messages exist before it.
    Ready {
        items: Vec<ChatItemView>,
        more: bool,
    },
    Unreadable,
    /// The path is not a session file of this run's store: refused, unread.
    Refused,
    /// No worker could be had: one could not be started, or none answered inside
    /// [`READ_DEADLINE`]. Answered as [`Refusal::ReadBusy`].
    Busy,
}

/// What one read of a session file DRAWS: one page of the window the open chat's
/// thread would draw, and whether older messages exist before it (pwa-parity S4).
///
/// Bounded by construction - [`THREAD_ITEMS`] rows, each cut to
/// [`MAX_ITEM_CHARS`] - which is why it is also what the cache keeps: a stored
/// session's line has no bound of its own, so caching parsed rows would hold up to
/// [`MAX_CACHED`] whole files in memory for a screen of [`THREAD_ITEMS`] rows.
#[derive(Debug, Clone, Default, PartialEq)]
struct Page {
    items: Vec<ChatItemView>,
    more: bool,
}

/// One cached read: the file it was read from (path, mtime, size) and the ready
/// page its newest read drew (`before == 0`).
#[derive(Default)]
struct Cache {
    entries: Vec<(Key, Page)>,
}

type Key = (PathBuf, u64, u64);

/// One read in flight. Releasing it is dropping it, on whichever thread finishes
/// the read - the request thread that timed out never gives the slot back early,
/// because the worker still holds the file.
struct Permit {
    saved: Arc<Saved>,
    released: AtomicBool,
}

impl Permit {
    /// The slot, claimed on the request thread BEFORE a worker is started, so a
    /// flood of taps is answered by the bound rather than by a thread per request.
    fn claim(saved: &Arc<Saved>) -> Option<Self> {
        let mut held = saved.in_flight.load(Ordering::SeqCst);
        loop {
            if held >= MAX_IN_FLIGHT {
                return None;
            }
            match saved.in_flight.compare_exchange(
                held,
                held + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => {
                    return Some(Self {
                        saved: Arc::clone(saved),
                        released: AtomicBool::new(false),
                    })
                }
                Err(now) => held = now,
            }
        }
    }

    /// Gives the slot back, once. A second call is answered by the flag, so the
    /// two owners of one permit - the request thread that claimed it and the
    /// worker's own clone - can never take the count below what they claimed.
    fn release(&self) {
        if !self.released.swap(true, Ordering::SeqCst) {
            self.saved.in_flight.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        self.release();
    }
}

impl Saved {
    /// A cell with nothing armed: every list answers
    /// [`Refusal::SavedUnavailable`] until the bridge installs both closures.
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs what the app answers when the phone asks what it has saved.
    pub fn arm_index(&self, index: SavedIndex) {
        *lock(&self.index) = Some(index);
    }

    /// Installs where a session file is read from, and the store it must stay
    /// inside.
    pub fn arm_files(&self, files: SavedFiles) {
        *lock(&self.files) = Some(files);
    }

    /// Installs how a read's worker is started, for a test that needs the failure
    /// a machine out of threads gives. The bridge never arms it: the default is
    /// the thread [`read_on_worker`](Self::read_on_worker) starts.
    pub fn arm_spawn(&self, spawn: SpawnWorker) {
        *lock(&self.spawn) = Some(spawn);
    }

    /// The JSON body of the saved-session list (phone-sessions S1, S8;
    /// pwa-parity S3).
    ///
    /// Most recent first, the open chats already excluded by the index the bridge
    /// answers with, up to [`MAX_SAVED`] rows from `offset` on, and the real
    /// `total` of what the filter and the search matched. Every row carries a
    /// name this run issued for that session.
    ///
    /// `workspace` is the optional filter: the opaque id of one workspace. A
    /// workspace this list does not hold answers an EMPTY list (with the chips it
    /// does hold), never an error - a chip whose workspace stopped having saved
    /// sessions draws nothing, which is the truth - and nothing is read to say
    /// it. An id that is not shaped like one is refused by the router before this
    /// function runs.
    ///
    /// `query` is the search box, matched on the server over EVERY stored
    /// session (the app's own rule: `gentle_app::matches_query` over the folded
    /// title and workspace label - case and accent insensitive, every word
    /// present). An offset past the end answers no rows and the real total.
    pub fn list(
        &self,
        filter: Option<&str>,
        query: Option<&str>,
        offset: usize,
    ) -> Result<String, Refusal> {
        let view = self.index_view()?;
        let now = now_ms();
        let all = recent_first(view.sessions);
        let chips = workspaces(&all);
        let in_workspace: Vec<&SavedSession> = match filter {
            None => all.iter().collect(),
            Some(id) => {
                let Some(chip) = chips.iter().find(|chip| chip.id == id) else {
                    // A workspace this list does not hold: nothing of it, and
                    // nothing touched to find that out.
                    return json(&PhoneSavedView {
                        at_ms: now as f64,
                        total: 0,
                        rows: Vec::new(),
                        workspaces: chip_rows(&chips),
                        chrome: appearance::chrome(view.language),
                    });
                };
                all.iter()
                    .filter(|session| session.workspace_key.as_deref() == Some(chip.key.as_str()))
                    .collect()
            }
        };
        let sessions: Vec<&SavedSession> = match query {
            Some(needle) if !needle.trim().is_empty() => in_workspace
                .into_iter()
                .filter(|session| matches_search(session, needle))
                .collect(),
            _ => in_workspace,
        };
        let page: Vec<&SavedSession> = sessions
            .iter()
            .skip(offset)
            .take(MAX_SAVED)
            .copied()
            .collect();
        let names = {
            let mut ids = lock(&self.ids);
            ids.keep(&all);
            page.iter()
                .map(|session| ids.name(&session.path))
                .collect::<Option<Vec<String>>>()
        };
        // A run whose CSPRNG cannot answer names nothing, and a list whose rows
        // cannot be named is not served rather than served unusable.
        let names = names.ok_or(Refusal::SavedUnavailable)?;
        let rows: Vec<PhoneSavedChatView> = page
            .iter()
            .zip(names)
            .map(|(session, id)| row(session, id, now))
            .collect();
        json(&PhoneSavedView {
            at_ms: now as f64,
            total: narrow(sessions.len()),
            rows,
            workspaces: chip_rows(&chips),
            chrome: appearance::chrome(view.language),
        })
    }

    /// The JSON body of one saved session's READ-ONLY transcript (phone-sessions
    /// S2; pwa-parity S4), one page at a time.
    ///
    /// The id is resolved through the index the app just answered with, and only
    /// then is the file named, confined and read - on a worker of its own, never
    /// here. An id this run never issued, one whose session left the index, and
    /// one that is not shaped like a name at all are the same bare 404, so a
    /// scanner learns nothing about which sessions exist.
    ///
    /// `before` is how many of the newest messages the page skips: `0` answers the
    /// newest [`THREAD_ITEMS`] rows, and the phone asks the next earlier page with
    /// `before = items already loaded`. The read walks the file backwards from its
    /// end and holds only one page, so a session past any size is read in parts.
    pub fn transcript(self: &Arc<Self>, id: &str, before: u32) -> Result<String, Refusal> {
        // The router already refused an id of the wrong shape; this is the same
        // rule where the id is USED, so no caller can bypass it.
        if !id_shaped(id) {
            return Err(Refusal::Chat);
        }
        let view = self.index_view()?;
        let Some(path) = lock(&self.ids).by_id.get(id).cloned() else {
            return Err(Refusal::Chat);
        };
        let Some(session) = view.sessions.iter().find(|session| session.path == path) else {
            return Err(Refusal::Chat);
        };
        let files = self.files()?;
        let Some(permit) = self.claim() else {
            return Err(Refusal::ReadBusy);
        };
        let now = now_ms();
        // NOTHING of the filesystem is touched on this thread: the worker confines
        // the path, opens it once, measures and reads that handle and parses what it
        // read. This thread only waits.
        let read = self.read_on_worker(PathBuf::from(&path), files, permit, before);
        let (state, items, more) = match read {
            Read::Ready { items, more } => (PhoneTranscriptStateView::Ready, items, more),
            Read::Unreadable => (PhoneTranscriptStateView::Unreadable, Vec::new(), false),
            // A path the sessions store does not own is not a session of it: the
            // same bare 404 an unknown id is.
            Read::Refused => return Err(Refusal::Chat),
            Read::Busy => return Err(Refusal::ReadBusy),
        };
        json(&PhoneSavedThreadView {
            at_ms: now_ms() as f64,
            chat: row(session, id.to_owned(), now),
            state,
            items,
            more,
            chrome: appearance::chrome(view.language),
        })
    }

    /// How many reads this cell has in flight right now: what the bound is made
    /// of, and what a test watches to see it hold.
    pub fn in_flight(&self) -> usize {
        self.in_flight.load(Ordering::SeqCst)
    }

    /// The session path behind one opaque id this run issued, for the caller that
    /// OPENS it (phone-sessions S4): `continue` resolves the id here and then asks
    /// the app's own index whether that session is still the list's.
    ///
    /// A name of the wrong shape and a name this run never issued are the same bare
    /// 404 ([`Refusal::Chat`]) an unknown route is, and nothing is touched to answer
    /// it: no `stat`, no open, no read. The path never leaves the app - it is the
    /// key the app's own session list is matched on, and the phone receives the chat
    /// id it opened and nothing else.
    ///
    /// This one does NOT consult the saved list the way [`Saved::transcript`] does,
    /// and the difference is the point: a session that was opened on the computer is
    /// no longer in that list, and a `continue` of it must answer "already open"
    /// rather than not found (S4's idempotence). Whether the index still holds it is
    /// the bridge's check, against the very list the sidebar draws.
    pub fn session_of(&self, id: &str) -> Result<String, Refusal> {
        if !id_shaped(id) {
            return Err(Refusal::Chat);
        }
        lock(&self.ids).by_id.get(id).cloned().ok_or(Refusal::Chat)
    }

    /// The app's answer as it is right now, or [`Refusal::SavedUnavailable`] for
    /// a run that armed no index.
    fn index_view(&self) -> Result<SavedIndexView, Refusal> {
        let index = lock(&self.index).clone().ok_or(Refusal::SavedUnavailable)?;
        Ok(index())
    }

    /// Where a session file is read from right now, or
    /// [`Refusal::SavedUnavailable`] for a run whose seam is not armed.
    fn files(&self) -> Result<Files, Refusal> {
        let files = lock(&self.files).clone().ok_or(Refusal::SavedUnavailable)?;
        files().ok_or(Refusal::SavedUnavailable)
    }

    /// One read in flight, or `None` when [`MAX_IN_FLIGHT`] already are.
    fn claim(self: &Arc<Self>) -> Option<Permit> {
        Permit::claim(self)
    }

    /// Reads one session file on a worker thread and waits [`READ_DEADLINE`] for
    /// it. The permit travels with the worker: a request that stops waiting does
    /// not hand the slot back while the file is still being read - and a worker
    /// that never starts gives the slot back in that branch, answering the bound's
    /// own refusal instead of a state about a file.
    fn read_on_worker(
        self: &Arc<Self>,
        path: PathBuf,
        files: Files,
        permit: Permit,
        before: u32,
    ) -> Read {
        let (tx, rx) = sync_channel(1);
        let this = Arc::clone(self);
        // The permit travels as a shared guard: the request thread keeps its own
        // copy until it knows whether a worker runs, and the worker's copy is what
        // holds the slot while the file is read.
        let permit = Arc::new(permit);
        let held = Arc::clone(&permit);
        let work: Box<dyn FnOnce() + Send> = Box::new(move || {
            let _permit = held;
            let _ = tx.send(this.read(&path, &files, before));
        });
        let spawned = match lock(&self.spawn).clone() {
            Some(spawn) => spawn(work),
            None => std::thread::Builder::new()
                .name("phone-saved-read".to_owned())
                .spawn(work)
                .map(|_worker| ()),
        };
        if spawned.is_err() {
            // The worker never started, so nothing was read and nothing is being
            // waited for: the slot goes back HERE, in this branch, instead of
            // being left to the moved closure to drop. `release` is idempotent, so
            // a closure that was dropped has already said the same thing.
            permit.release();
            return Read::Busy;
        }
        // A worker is reading: its own copy owns the slot until it is done, and
        // this thread's copy is handed over here.
        drop(permit);
        match rx.recv_timeout(READ_DEADLINE) {
            Ok(read) => read,
            Err(RecvTimeoutError::Timeout) => Read::Busy,
            Err(RecvTimeoutError::Disconnected) => Read::Unreadable,
        }
    }

    /// One file, opened ONCE and read backwards from its end, off the request
    /// thread (pwa-parity S4).
    ///
    /// The confinement comes first and it is the worker's too: a path outside this
    /// run's store (or one that climbs out of it, or a link that leaves it) is
    /// refused before the file is opened at all. Then ONE open, and the handle it
    /// answers is what is measured and read, so the bytes that become the
    /// transcript are the bytes of the file that was measured and never a second
    /// resolution of the same path. The newest page (`before == 0`) is kept for the
    /// file it was read from (path, modified, size), so a second tap on a row that
    /// did not move costs no scan.
    fn read(&self, path: &Path, files: &Files, before: u32) -> Read {
        if !confined(&files.store, path) {
            return Read::Refused;
        }
        // The seam answers `Ok(None)` for a path that is not there and its own
        // message for one that cannot be opened: with no handle there is nothing to
        // measure and nothing to read, which is the state this is.
        let Ok(Some(mut file)) = (files.open)(path) else {
            return Read::Unreadable;
        };
        let Ok(meta) = file.metadata() else {
            return Read::Unreadable;
        };
        let key: Key = (path.to_path_buf(), modified_ms(&meta), meta.len());
        if before == 0 {
            if let Some(page) = self.cached(&key) {
                return Read::Ready {
                    items: page.items,
                    more: page.more,
                };
            }
        }
        let Ok(page) = page_backwards(&mut file, meta.len(), before as usize) else {
            return Read::Unreadable;
        };
        if before == 0 {
            self.remember(key, &page);
        }
        Read::Ready {
            items: page.items,
            more: page.more,
        }
    }

    /// The tail one read of `key` already drew, if it is still the file it was read
    /// from.
    fn cached(&self, key: &Key) -> Option<Page> {
        let cache = lock(&self.cache);
        cache
            .entries
            .iter()
            .find(|(cached, _)| cached == key)
            .map(|(_, tail)| tail.clone())
    }

    /// Keeps one read's tail, newest first, dropping the oldest past
    /// [`MAX_CACHED`].
    fn remember(&self, key: Key, page: &Page) {
        let mut cache = lock(&self.cache);
        cache.entries.retain(|(cached, _)| cached != &key);
        cache.entries.insert(0, (key, page.clone()));
        cache.entries.truncate(MAX_CACHED);
    }
}

impl Ids {
    /// The name this run gave `path`, issuing one the first time it is asked.
    /// `None` only when the operating system's random source cannot answer: a
    /// name that is not random is not an opaque id.
    fn name(&mut self, path: &str) -> Option<String> {
        if let Some(id) = self.by_path.get(path) {
            return Some(id.clone());
        }
        loop {
            let Ok(id) = fresh_prefix() else {
                return None;
            };
            // A name already issued to another session is never reused: two
            // sessions must never answer to one tap.
            if self.by_id.contains_key(&id) {
                continue;
            }
            self.by_path.insert(path.to_owned(), id.clone());
            self.by_id.insert(id.clone(), path.to_owned());
            return Some(id);
        }
    }

    /// Forgets every name whose session the index no longer holds: a session that
    /// was deleted, or opened on the computer (the list excludes those), is gone
    /// from the list and its name answers 404 from then on.
    fn keep(&mut self, sessions: &[SavedSession]) {
        let live: HashSet<&str> = sessions
            .iter()
            .map(|session| session.path.as_str())
            .collect();
        self.by_path.retain(|path, _| live.contains(path.as_str()));
        self.by_id.retain(|_, path| live.contains(path.as_str()));
    }
}

/// Whether `id` is shaped like one of the names this module issues: exactly
/// [`ID_HEX_LEN`] lowercase hex characters, which can hold no separator, no `.`
/// and no path of any kind.
///
/// The router applies it BEFORE the cell is reached, so a raw path, a `..` or an
/// id of any other shape never even looks at the app's index.
pub fn id_shaped(id: &str) -> bool {
    id.len() == ID_HEX_LEN
        && id
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `path` may be a session file of `store`.
///
/// The rule the app's two other session readers apply (`bridge::transcript` and
/// `bridge::chat_profile`): by SPELLING, no `..` component anywhere, ending in
/// `.jsonl` (the extension the session list itself matches exactly), and inside
/// the store. And, once the file is on disk, by RESOLUTION: a symlink that leaves
/// the store is not a session file of it, whatever it is named.
pub fn confined(store: &Path, path: &Path) -> bool {
    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return false;
    }
    if path.extension() != Some(OsStr::new("jsonl")) {
        return false;
    }
    if !path.starts_with(store) {
        return false;
    }
    // A path that is not there has no target to resolve; the read reports it
    // missing, and the lexical rule above already said it may be one.
    match (std::fs::canonicalize(store), std::fs::canonicalize(path)) {
        (Ok(root), Ok(real)) => real.starts_with(root),
        _ => true,
    }
}

/// Whether one stored session matches the search box (pwa-parity S3): the app's
/// own search rule over the two things a phone row shows - its title and the
/// workspace label. The title is already the sidebar's own cut, so what the row
/// draws is what the search matches.
fn matches_search(session: &SavedSession, query: &str) -> bool {
    let key = gentle_app::folded_key(&[
        session.title.as_str(),
        session.workspace.as_deref().unwrap_or(""),
    ]);
    gentle_app::matches_query(&key, query)
}

/// The sessions, most recent first. The index's own order is not this module's
/// to assume, and the tie-break is the path, so two rows that moved in the same
/// millisecond always read in the same order.
fn recent_first(mut sessions: Vec<SavedSession>) -> Vec<SavedSession> {
    sessions.sort_by(|left, right| {
        right
            .modified_ms
            .cmp(&left.modified_ms)
            .then_with(|| left.path.cmp(&right.path))
    });
    sessions
}

/// One workspace with saved sessions, as the chips are built from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Chip {
    id: String,
    label: String,
    key: String,
    count: u32,
    /// The newest saved session of it: what the chips are ordered by.
    newest_ms: u64,
}

/// The workspaces that hold at least one saved session, most recent first and
/// with its real count.
///
/// Grouped by the app's own workspace KEY, named by the label the app gave it,
/// and identified by [`workspace::id_of`] of that key, so a chip and an open
/// chat's `workspace_id` name the same folder the same way.
fn workspaces(sessions: &[SavedSession]) -> Vec<Chip> {
    let mut chips: Vec<Chip> = Vec::new();
    for session in sessions {
        let (Some(key), Some(label)) = (
            session.workspace_key.as_deref(),
            session.workspace.as_deref(),
        ) else {
            // A session whose folder has no name belongs to no workspace: it is
            // listed (S1 lists the sessions, not the folders) and filtered by
            // nothing.
            continue;
        };
        let Some(id) = workspace::id_of(key) else {
            continue;
        };
        match chips.iter_mut().find(|chip| chip.key == key) {
            Some(chip) => {
                chip.count = chip.count.saturating_add(1);
                chip.newest_ms = chip.newest_ms.max(session.modified_ms);
            }
            None => chips.push(Chip {
                id,
                label: label.to_owned(),
                key: key.to_owned(),
                count: 1,
                newest_ms: session.modified_ms,
            }),
        }
    }
    chips.sort_by(|left, right| {
        right
            .newest_ms
            .cmp(&left.newest_ms)
            .then_with(|| left.key.cmp(&right.key))
    });
    chips
}

/// The chip rows the contract carries: bounded, most recent first.
fn chip_rows(chips: &[Chip]) -> Vec<PhoneWorkspaceView> {
    chips
        .iter()
        .take(MAX_PHONE_WORKSPACES)
        .map(|chip| PhoneWorkspaceView {
            id: chip.id.clone(),
            label: chip.label.clone(),
            count: narrow(usize::try_from(chip.count).unwrap_or(usize::MAX)),
        })
        .collect()
}

/// One row of the list, as both the list and the transcript's header draw it.
fn row(session: &SavedSession, id: String, now: u64) -> PhoneSavedChatView {
    PhoneSavedChatView {
        id,
        title: session.title.clone(),
        workspace: session.workspace.clone(),
        message_count: session.message_count,
        age_ms: Some(now.saturating_sub(session.modified_ms) as f64),
    }
}

/// How large one backwards step of the transcript scan is: the window doubles
/// from it when an incomplete line starts before the window's edge, so an
/// ordinary file of messages is read with one small read.
const SCAN_STEP: u64 = 64 * 1024;

/// The longest session-file line one page read parses (pwa-parity S4). A line
/// past it is skipped rather than held whole: the row's text is capped at
/// [`MAX_ITEM_CHARS`] anyway, and a single giant line would cost the phone's
/// worker a body it never draws.
const MAX_LINE_BYTES: usize = 1024 * 1024;

/// One page of the stored session's thread, read BACKWARDS from the end of the
/// file (pwa-parity S4).
///
/// `before` is how many of the newest PROJECTED messages (the ones
/// [`message_from_session_line`] keeps) the page skips. The scan walks complete
/// lines from the last one to the first, keeps the [`THREAD_ITEMS`] messages of
/// the page (ids `prov-r<n>` naming the message's place from the newest, so a row
/// keeps its id across pages), and stops as soon as one older message proves that
/// `more` is true - never reading the whole file for one page.
fn page_backwards(file: &mut std::fs::File, len: u64, before: usize) -> std::io::Result<Page> {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let mut collector = Collector::new(before);
    let mut pos = len;
    let mut step = SCAN_STEP;
    // The right part of a line whose start lies before the current window's edge.
    let mut carry: Vec<u8> = Vec::new();
    // A line already past MAX_LINE_BYTES and dropped: the pieces to its left
    // belong to the same line until a newline boundary is crossed, and must
    // never be fed as a line of their own.
    let mut oversized = false;
    while pos > 0 && !collector.done {
        let size = step.min(pos);
        let start = pos - size;
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = vec![0u8; size as usize];
        file.read_exact(&mut bytes)?;
        pos = start;
        let pieces: Vec<&[u8]> = bytes.split(|byte| *byte == b'\n').collect();
        for index in (0..pieces.len()).rev() {
            let piece = pieces[index];
            let left_open = index == 0 && start > 0;
            if oversized {
                // The rightmost piece continues the dropped line; it ends at the
                // newline before it (a newline inside this chunk, or the file's
                // start). Nothing of it is fed.
                if index == pieces.len() - 1 && !left_open {
                    oversized = false;
                }
                continue;
            }
            if index == pieces.len() - 1 {
                if carry.is_empty() && !left_open {
                    collector.feed(piece);
                    continue;
                }
                if carry.len().saturating_add(piece.len()) > MAX_LINE_BYTES {
                    // The line is past the bound: it is dropped whole, and its
                    // left part (still in earlier chunks, when this window opened
                    // inside it) is skipped until a newline boundary.
                    carry.clear();
                    oversized = left_open;
                    continue;
                }
                let mut joined = Vec::with_capacity(piece.len() + carry.len());
                joined.extend_from_slice(piece);
                joined.extend_from_slice(&carry);
                if left_open {
                    if joined.len() >= MAX_LINE_BYTES {
                        carry.clear();
                        oversized = true;
                    } else {
                        carry = joined;
                    }
                } else {
                    collector.feed(&joined);
                    carry.clear();
                }
            } else if left_open {
                carry = piece.to_vec();
            } else {
                collector.feed(piece);
            }
        }
        // A window that closed at a newline boundary needs no growth: the next
        // step starts at a line end. One that did not is one long line - grow.
        step = if carry.is_empty() && !oversized {
            SCAN_STEP
        } else {
            step.saturating_mul(2).min(MAX_LINE_BYTES as u64)
        };
    }
    Ok(collector.finish())
}

/// Walks one page's lines from the newest to the oldest (pwa-parity S4): the
/// collector counts projected messages from the end, skips `before` of them, and
/// keeps the next [`THREAD_ITEMS`].
struct Collector {
    before: usize,
    seen: usize,
    messages: Vec<ChatMessage>,
    more: bool,
    done: bool,
}

impl Collector {
    fn new(before: usize) -> Self {
        Self {
            before,
            seen: 0,
            messages: Vec::new(),
            more: false,
            done: false,
        }
    }

    /// One complete line of the file, fed from the newest to the oldest.
    fn feed(&mut self, line: &[u8]) {
        if self.done || line.is_empty() {
            return;
        }
        let Ok(text) = std::str::from_utf8(line) else {
            return;
        };
        let text = text.trim_end_matches('\r');
        if text.trim().is_empty() {
            return;
        }
        // The id names the message's place from the NEWEST projected message, so
        // the same row keeps the same id across pages and reloads.
        let reverse = self.seen;
        let Some(message) = message_from_session_line(text, String::new()) else {
            return;
        };
        self.seen += 1;
        if reverse < self.before {
            return;
        }
        if self.messages.len() < THREAD_ITEMS {
            self.messages.push(ChatMessage {
                id: format!("{PROVISIONAL_PREFIX}r{reverse}"),
                ..message
            });
            return;
        }
        // One older message beyond the page: older turns exist to ask for.
        self.more = true;
        self.done = true;
    }

    /// The page in the thread's own order (oldest first), each text row cut to
    /// [`MAX_ITEM_CHARS`] and drawn by the window's own builder with no images: a
    /// stored session the app does not hold has none of this run's attachments in
    /// memory.
    fn finish(self) -> Page {
        let mut messages = self.messages;
        messages.reverse();
        let rows: Vec<ChatItem> = messages
            .iter()
            .map(|message| ChatItem::Text(cut(message)))
            .collect();
        Page {
            items: view::window_rows("", &rows, &Images::default()),
            more: self.more,
        }
    }
}

/// One row as the phone may carry it: the same message with its text cut to
/// [`MAX_ITEM_CHARS`].
fn cut(message: &ChatMessage) -> ChatMessage {
    ChatMessage {
        text: truncate(&message.text, MAX_ITEM_CHARS),
        ..message.clone()
    }
}

/// When the file last moved, in epoch milliseconds, or `0` for a timestamp the
/// clock cannot place (a file dated before 1970).
fn modified_ms(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

/// The one place a saved view becomes bytes.
fn json<T: serde::Serialize>(value: &T) -> Result<String, Refusal> {
    serde_json::to_string(value).map_err(|_| Refusal::SavedUnavailable)
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// phone from listing or reading.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests;

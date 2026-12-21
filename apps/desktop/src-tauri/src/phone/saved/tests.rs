//! What the saved-session cell answers (phone-sessions S1, S2, S3): the list, the
//! read-only transcript, the opaque names, the bound on reads in flight and the
//! cache in front of them.
//!
//! Every test here works on a scratch folder OUTSIDE the worktree and on the real
//! reader the bridge arms, so what is asserted is the behaviour a phone meets: a
//! name this run issued, a file inside the store, and the four answers a read can
//! give (ready, too long, unreadable, busy).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use super::*;
use crate::contract::{MessageRole, PhoneSavedView};

/// How long a test waits for a worker to reach a state: a bounded wait, never a
/// hang.
const WAIT: Duration = Duration::from_secs(10);

/// One scratch sessions store and the cell over it: the sessions the index holds,
/// the file opener, and how many times it was asked to open a file.
struct Cell {
    saved: Arc<Saved>,
    /// The sessions the index answers with. A test changes it to say the desktop
    /// opened a chat, or deleted a session.
    sessions: Arc<Mutex<Vec<SavedSession>>>,
    /// Every call of the opener seam: the count is how many files the reader really
    /// opened. One read opens its file ONCE and measures and reads that handle, so
    /// this is also the number of reads.
    opens: Arc<AtomicUsize>,
    _dir: tempfile::TempDir,
}

impl Cell {
    /// A cell over a fresh scratch store, with `sessions` listed and no file on
    /// disk yet.
    fn new(sessions: &[&str]) -> Self {
        Self::over(sessions, real_open)
    }

    /// The same over an opener the test names, so a read can be counted, blocked or
    /// failed on purpose.
    fn over(
        sessions: &[&str],
        open: impl Fn(&Path) -> Result<Option<std::fs::File>, String> + Send + Sync + 'static,
    ) -> Self {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let store = dir.path().join("sessions");
        std::fs::create_dir_all(&store).expect("the scratch store");
        let saved = Arc::new(Saved::new());
        let listed: Vec<SavedSession> = sessions
            .iter()
            .enumerate()
            .map(|(index, path)| SavedSession {
                path: (*path).to_owned(),
                title: format!("Sesión {index}"),
                workspace: Some("gentle-desk".to_owned()),
                workspace_key: Some("home/me/gentle-desk".to_owned()),
                modified_ms: 1_000 * (index as u64 + 1),
                message_count: 3,
            })
            .collect();
        let shared = Arc::new(Mutex::new(listed));
        let answer = Arc::clone(&shared);
        saved.arm_index(Arc::new(move || SavedIndexView {
            sessions: answer.lock().expect("the index").clone(),
            language: Language::En,
        }));
        let opens = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&opens);
        let store_for_read = store.clone();
        let open = Arc::new(open);
        saved.arm_files(Arc::new(move || {
            let counter = Arc::clone(&counter);
            let open = Arc::clone(&open);
            Some(Files {
                store: store_for_read.clone(),
                open: Arc::new(move |path: &Path| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    open(path)
                }),
            })
        }));
        Self {
            saved,
            sessions: shared,
            opens,
            _dir: dir,
        }
    }

    fn store(&self) -> PathBuf {
        self._dir.path().join("sessions")
    }

    /// One session file inside the store, written with `text`.
    fn write(&self, name: &str, text: &str) -> PathBuf {
        let project = self.store().join("--home-me-gentle-desk--");
        std::fs::create_dir_all(&project).expect("the project folder");
        let path = project.join(name);
        std::fs::write(&path, text).expect("the session file");
        path
    }

    /// The name this run issued for `path`, issuing the ids with a list first.
    fn id_of(&self, path: &str) -> String {
        let _ = self.saved.list(None, None, 0).expect("the list answers");
        id_named(&self.saved, path)
    }

    fn list(&self) -> PhoneSavedView {
        let body = self.saved.list(None, None, 0).expect("the list answers");
        serde_json::from_str(&body).expect("the list is the contract's own shape")
    }

    fn transcript(&self, id: &str) -> Result<PhoneSavedThreadView, Refusal> {
        self.transcript_before(id, 0)
    }

    fn transcript_before(&self, id: &str, before: u32) -> Result<PhoneSavedThreadView, Refusal> {
        Arc::clone(&self.saved)
            .transcript(id, before)
            .map(|body| serde_json::from_str(&body).expect("the transcript is the contract"))
    }
}

/// The real opener of one session file: the handle itself, `None` for a path that
/// is not there, and the operating system's message for one that cannot be opened.
fn real_open(path: &Path) -> Result<Option<std::fs::File>, String> {
    match std::fs::File::open(path) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

/// The name `path` was issued, read from the cell's own table.
fn id_named(saved: &Saved, path: &str) -> String {
    lock(&saved.ids)
        .by_path
        .get(path)
        .cloned()
        .unwrap_or_else(|| panic!("`{path}` was named"))
}

/// One session-file line carrying a user message, in the shape the session reader
/// projects.
fn line(text: &str) -> String {
    format!(
        "{{\"type\":\"message\",\"message\":{{\"role\":\"user\",\"content\":{}}}}}\n",
        serde_json::to_string(text).expect("a JSON string")
    )
}

/// A gate a read waits on until the test opens it, so two reads can be held in
/// flight at once.
#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    fn wait(&self) {
        let mut open = self.open.lock().expect("the gate");
        while !*open {
            open = self.changed.wait(open).expect("the gate");
        }
    }

    fn open(&self) {
        *self.open.lock().expect("the gate") = true;
        self.changed.notify_all();
    }
}

/// Waits, bounded, for `probe` to answer true.
fn until(what: &str, mut probe: impl FnMut() -> bool) {
    let deadline = Instant::now() + WAIT;
    while !probe() {
        assert!(Instant::now() < deadline, "waited {WAIT:?} for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What the cache keeps of every file it holds, as (rows, longest row in
/// characters): the memory a tap on an already-read row costs afterwards. The kept
/// rows are the ones the phone is drawn, so the count is measured on their text.
fn retained(saved: &Saved) -> (usize, usize) {
    let cache = lock(&saved.cache);
    let mut rows = 0;
    let mut longest = 0;
    for (_key, tail) in cache.entries.iter() {
        rows += tail.items.len();
        for item in &tail.items {
            if let ChatItemView::Message(message) = item {
                longest = longest.max(message.text.chars().count());
            }
        }
    }
    (rows, longest)
}

#[test]
fn the_list_is_most_recent_first_bounded_and_counted() {
    let paths: Vec<String> = (0..60)
        .map(|index| format!("/sessions/p{index}.jsonl"))
        .collect();
    let listed: Vec<&str> = paths.iter().map(String::as_str).collect();
    let cell = Cell::new(&listed);
    let list = cell.list();

    assert_eq!(list.rows.len(), MAX_SAVED, "the rows are bounded");
    assert_eq!(list.total, 60, "the total is the real count");
    // Most recent first: the index's own order is not this module's to assume.
    assert_eq!(list.rows[0].title, "Sesión 59");
    assert_eq!(list.rows[MAX_SAVED - 1].title, "Sesión 10");
    assert!(list.chrome.language == crate::contract::LanguageView::En);
}

#[test]
fn every_row_names_its_session_with_an_opaque_id_and_never_a_path() {
    let cell = Cell::new(&["/sessions/a.jsonl", "/sessions/b.jsonl"]);
    let list = cell.list();
    let first = &list.rows[0];
    let second = &list.rows[1];

    assert_eq!(first.id.len(), ID_HEX_LEN);
    assert!(id_shaped(&first.id));
    assert_ne!(first.id, second.id, "two sessions never share a name");
    for row in &list.rows {
        assert!(!row.id.contains('/'), "no id carries a separator");
        assert!(!row.id.contains('\\'));
        assert!(!row.id.contains(".."), "no id is a path");
        assert_eq!(row.workspace.as_deref(), Some("gentle-desk"), "a label");
        assert!(!row.workspace.as_deref().unwrap_or("").contains('/'));
    }
    // The same row names the same way twice: a refresh never invalidates a tap.
    let again = cell.list();
    assert_eq!(again.rows[0].id, first.id);
    assert_eq!(again.rows[1].id, second.id);
}

#[test]
fn a_session_the_index_drops_leaves_the_list_and_its_name_dies() {
    let cell = Cell::new(&["/sessions/a.jsonl", "/sessions/b.jsonl"]);
    let kept = cell.id_of("/sessions/b.jsonl");

    // The desktop opened `a`: the index the bridge answers with stops listing it,
    // and a tap on the name it had is the bare 404.
    let tapped = cell.id_of("/sessions/a.jsonl");
    cell.sessions
        .lock()
        .expect("the index")
        .retain(|session| session.path != "/sessions/a.jsonl");

    let list = cell.list();
    assert_eq!(list.total, 1);
    assert_eq!(list.rows.len(), 1);
    assert_eq!(cell.transcript(&tapped).unwrap_err(), Refusal::Chat);
    assert_eq!(cell.transcript(&tapped).unwrap_err().status(), 404);
    // The session that stayed keeps its name.
    assert_eq!(list.rows[0].id, kept);
}

#[test]
fn an_unknown_name_is_a_404_and_never_touches_a_file() {
    let cell = Cell::new(&["/sessions/a.jsonl"]);
    let known = cell.id_of("/sessions/a.jsonl");
    assert_eq!(cell.opens.load(Ordering::SeqCst), 0, "naming opens nothing");

    // A name of the right shape this run never issued.
    let unknown = "0".repeat(ID_HEX_LEN);
    assert_ne!(unknown, known);
    let error = cell.transcript(&unknown).unwrap_err();
    assert_eq!(error, Refusal::Chat);
    assert_eq!(error.status(), 404);
    assert_eq!(error.reason(), "not found");
    assert_eq!(
        cell.opens.load(Ordering::SeqCst),
        0,
        "nothing is opened for an unknown name"
    );
}

#[test]
fn a_boundary_value_that_is_a_path_is_never_a_name() {
    for value in [
        "/sessions/a.jsonl",
        "..",
        "../a.jsonl",
        "sessions/a.jsonl",
        "a.jsonl",
        &"A".repeat(ID_HEX_LEN),
        &"g".repeat(ID_HEX_LEN),
        &"0".repeat(ID_HEX_LEN + 1),
    ] {
        assert!(!id_shaped(value), "`{value}` is not a name");
    }
    assert!(id_shaped(&"0".repeat(ID_HEX_LEN)));
}

#[test]
fn the_transcript_is_the_open_threads_tail_with_every_row_cut() {
    let cell = Cell::new(&[]);
    let mut text = String::new();
    for index in 0..(THREAD_ITEMS + 10) {
        text.push_str(&line(&format!("mensaje {index}")));
    }
    // One row far past the row bound: the response can never grow with the file.
    text.push_str(&line(&"x".repeat(MAX_ITEM_CHARS * 3)));
    let path = cell.write("long.jsonl", &text);
    let index = path.to_string_lossy().into_owned();
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión long".to_owned(),
        workspace: Some("gentle-desk".to_owned()),
        workspace_key: Some("home/me/gentle-desk".to_owned()),
        modified_ms: 5_000,
        message_count: 61,
    });
    let id = cell.id_of(&index);

    let view = cell.transcript(&id).expect("the transcript answers");
    assert_eq!(view.state, PhoneTranscriptStateView::Ready);
    assert_eq!(
        view.items.len(),
        THREAD_ITEMS,
        "the same window as the chat"
    );
    assert!(view.more, "eleven older messages exist before this page");
    let last = match view.items.last().expect("a tail row") {
        ChatItemView::Message(message) => message,
        other => panic!("a file row is a message: {other:?}"),
    };
    assert_eq!(last.role, MessageRole::User);
    // The row the file wrote whole comes back bounded.
    assert!(last.text.chars().count() <= MAX_ITEM_CHARS + 1);
    assert_eq!(view.chat.id, id, "the header row is the list's own row");
    assert_eq!(view.chat.message_count, 61);
}

#[test]
fn a_file_past_the_cap_reads_its_last_page_backwards() {
    // pwa-parity S4: a session past the whole-file cap is READ on the phone in
    // pages - the newest page comes from the end of the file, without reading it
    // whole and with no "too long" dead end.
    let cell = Cell::new(&["/sessions/huge.jsonl"]);
    let cap = gentle_core::chat::SESSION_FILE_MAX_BYTES;
    let mut text = String::new();
    let mut count = 0;
    while text.len() <= cap {
        let filler = format!("{}-{count}", "x".repeat(MAX_ITEM_CHARS));
        text.push_str(&line(&filler));
        count += 1;
    }
    let path = cell.write("huge.jsonl", &text);
    let index = path.to_string_lossy().into_owned();
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión huge".to_owned(),
        workspace: Some("gentle-desk".to_owned()),
        workspace_key: Some("home/me/gentle-desk".to_owned()),
        modified_ms: 5_000,
        message_count: count,
    });
    let id = cell.id_of(&index);

    let view = cell
        .transcript(&id)
        .expect("a long transcript answers its newest page");
    assert_eq!(view.state, PhoneTranscriptStateView::Ready);
    assert_eq!(view.items.len(), THREAD_ITEMS, "one bounded page");
    assert!(view.more, "older messages exist before it");
    assert_eq!(
        cell.opens.load(Ordering::SeqCst),
        1,
        "one open, and the page read from its end"
    );
    let last = match view.items.last().expect("a row") {
        ChatItemView::Message(message) => message,
        other => panic!("a file row is a message: {other:?}"),
    };
    assert!(
        last.text.chars().count() <= MAX_ITEM_CHARS + 1,
        "and every row of the page is cut (the cut mark included)"
    );
}

#[test]
fn a_file_that_cannot_be_read_says_so() {
    // Missing on disk: the stat is what says it, and nothing is read.
    let cell = Cell::new(&[]);
    let missing = cell.store().join("gone.jsonl");
    let index = missing.to_string_lossy().into_owned();
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión gone".to_owned(),
        workspace: None,
        workspace_key: None,
        modified_ms: 5_000,
        message_count: 1,
    });
    let id = cell.id_of(&index);
    let view = cell
        .transcript(&id)
        .expect("the transcript answers a state");
    assert_eq!(view.state, PhoneTranscriptStateView::Unreadable);
    assert!(view.items.is_empty());

    // Present, and the seam cannot open it.
    let failing = Cell::over(&[], |_| {
        Err::<Option<std::fs::File>, String>("permission denied".to_owned())
    });
    let path = failing.write("locked.jsonl", &line("hola"));
    let index = path.to_string_lossy().into_owned();
    failing
        .sessions
        .lock()
        .expect("the index")
        .push(SavedSession {
            path: index.clone(),
            title: "Sesión locked".to_owned(),
            workspace: None,
            workspace_key: None,
            modified_ms: 5_000,
            message_count: 1,
        });
    let id = failing.id_of(&index);
    let view = failing
        .transcript(&id)
        .expect("the transcript answers a state");
    assert_eq!(view.state, PhoneTranscriptStateView::Unreadable);
    assert!(view.items.is_empty());
    assert_eq!(failing.opens.load(Ordering::SeqCst), 1, "it was tried");
}

#[test]
fn a_second_tap_on_a_row_that_did_not_move_is_served_from_the_cache() {
    // The opener counts its calls, and the test chooses which file the NEXT tap gets
    // a handle to: the tap after that one may be handed a DIFFERENT file of exactly
    // the same size and the same modified time, which the cache's key cannot tell
    // from the first. What such a tap answers is therefore the cache's answer - a
    // read of that handle would draw `segunda`.
    let next: Arc<Mutex<Option<PathBuf>>> = Arc::new(Mutex::new(None));
    let chosen = Arc::clone(&next);
    let cell = Cell::over(&[], move |path| {
        let target = chosen.lock().expect("the choice").take();
        let target = target.as_deref().unwrap_or(path);
        real_open(target)
    });
    let path = cell.write("same.jsonl", &line("primera"));
    let decoy = path.with_file_name("decoy.jsonl");
    std::fs::write(&decoy, line("segunda")).expect("the decoy");
    let index = path.to_string_lossy().into_owned();
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión same".to_owned(),
        workspace: None,
        workspace_key: None,
        modified_ms: 5_000,
        message_count: 1,
    });
    let id = cell.id_of(&index);

    let first = cell.transcript(&id).expect("the first tap");
    assert_eq!(first.items.len(), 1);

    // Same size, same stamp: the two files are one key to the cache.
    let stamp = std::fs::metadata(&path)
        .expect("the file")
        .modified()
        .expect("a stamp");
    std::fs::File::options()
        .write(true)
        .open(&decoy)
        .expect("the decoy")
        .set_modified(stamp)
        .expect("the same stamp");
    let (kept, stood_in) = (
        std::fs::metadata(&path).expect("the file"),
        std::fs::metadata(&decoy).expect("the decoy"),
    );
    assert_eq!(kept.len(), stood_in.len(), "one size");
    assert_eq!(
        kept.modified().expect("a stamp"),
        stood_in.modified().expect("a stamp"),
        "one modified time"
    );

    *next.lock().expect("the choice") = Some(decoy.clone());
    let second = cell.transcript(&id).expect("the second tap");
    assert_eq!(first.state, second.state);
    assert_eq!(first.items, second.items, "one parse, one set of rows");
    assert_eq!(first.more, second.more);
    assert_eq!(
        cell.opens.load(Ordering::SeqCst),
        2,
        "one open per tap, and the second one parsed nothing"
    );

    // The file moved: a different size is a different file to the cache, and the
    // next tap reads it again.
    std::fs::write(&path, format!("{}{}", line("primera"), line("segunda")))
        .expect("the file grew");
    let third = cell.transcript(&id).expect("the third tap");
    assert_eq!(
        cell.opens.load(Ordering::SeqCst),
        3,
        "a moved file re-reads"
    );
    assert_eq!(third.items.len(), 2, "and its new row is drawn");
}

/// The cache keeps what the phone would DRAW, never what the file held: the tail
/// window with every row cut. A stored session's line has no bound of its own, so
/// a cache of whole rows would keep up to [`MAX_CACHED`] sessions in memory - four
/// files nobody asked to read again.
#[test]
fn the_cache_keeps_the_cut_tail_and_never_the_whole_file() {
    let cell = Cell::new(&[]);
    let mut text = String::new();
    for index in 0..(THREAD_ITEMS + 5) {
        text.push_str(&line(&format!("mensaje {index}")));
    }
    // One row far past the row bound, as a stored session's line can be.
    text.push_str(&line(&"x".repeat(MAX_ITEM_CHARS * 4)));
    let path = cell.write("huge-row.jsonl", &text);
    let index = path.to_string_lossy().into_owned();
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión huge-row".to_owned(),
        workspace: None,
        workspace_key: None,
        modified_ms: 5_000,
        message_count: 56,
    });
    let id = cell.id_of(&index);

    let first = cell.transcript(&id).expect("the first tap");
    let second = cell.transcript(&id).expect("the second tap");
    assert_eq!(
        cell.opens.load(Ordering::SeqCst),
        2,
        "one open per tap, and the second tap parsed nothing"
    );
    assert_eq!(first.items, second.items, "the cache answers what it drew");

    let (rows, longest) = retained(&cell.saved);
    assert_eq!(rows, THREAD_ITEMS, "the tail window, not the whole file");
    assert!(
        longest <= MAX_ITEM_CHARS + 1,
        "every kept row is already cut, and {longest} characters is not"
    );
}

#[test]
fn a_read_runs_off_the_request_thread_and_at_most_two_are_in_flight() {
    let gate = Arc::new(Gate::default());
    let waited = Arc::clone(&gate);
    let cell = Cell::over(&[], move |path| {
        waited.wait();
        real_open(path)
    });
    let path = cell.write("held.jsonl", &line("hola"));
    let index = path.to_string_lossy().into_owned();
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión held".to_owned(),
        workspace: None,
        workspace_key: None,
        modified_ms: 5_000,
        message_count: 1,
    });
    let id = cell.id_of(&index);

    let first = {
        let saved = Arc::clone(&cell.saved);
        let id = id.clone();
        std::thread::spawn(move || saved.transcript(&id, 0))
    };
    let second = {
        let saved = Arc::clone(&cell.saved);
        let id = id.clone();
        std::thread::spawn(move || saved.transcript(&id, 0))
    };
    until("two reads in flight", || cell.saved.in_flight() == 2);

    // The third request is answered at once, by the bound, and never runs the
    // read on this thread: the two workers are both still waiting on the gate.
    let refused = cell.transcript(&id).unwrap_err();
    assert_eq!(refused, Refusal::ReadBusy);
    assert_eq!(refused.status(), 503);
    assert_eq!(cell.saved.in_flight(), MAX_IN_FLIGHT, "no third slot");

    Gate::open(&gate);
    assert!(first.join().expect("the first read").is_ok());
    assert!(second.join().expect("the second read").is_ok());
    until("the slots come back", || cell.saved.in_flight() == 0);
    assert!(cell.transcript(&id).is_ok(), "the bound releases");
}

/// A worker that cannot be STARTED is not a fact about the file: the slot it
/// claimed goes back in that branch, and the request is answered the same
/// [`Refusal::ReadBusy`] the bound answers - never the "unreadable" state, which
/// would say something about a file nobody managed to open.
#[test]
fn a_worker_that_cannot_start_gives_its_slot_back_and_answers_busy() {
    let cell = Cell::new(&[]);
    cell.saved.arm_spawn(Arc::new(|_work| {
        Err(std::io::Error::other("no thread to be had"))
    }));
    let path = cell.write("held.jsonl", &line("hola"));
    let index = path.to_string_lossy().into_owned();
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión held".to_owned(),
        workspace: None,
        workspace_key: None,
        modified_ms: 5_000,
        message_count: 1,
    });
    let id = cell.id_of(&index);

    // Every request is answered the busy refusal, and no slot is left behind: a
    // leak would turn the bound into a permanent refusal after one failure.
    for _ in 0..(MAX_IN_FLIGHT + 3) {
        let error = cell.transcript(&id).unwrap_err();
        assert_eq!(error, Refusal::ReadBusy);
        assert_eq!(error.status(), 503);
        assert_eq!(cell.saved.in_flight(), 0, "the slot came back");
    }
    assert_eq!(cell.opens.load(Ordering::SeqCst), 0, "nothing was read");

    // The slot was given back, not spent: a worker that CAN start serves the same
    // id, and hands the slot back when it is done.
    cell.saved.arm_spawn(Arc::new(|work| {
        std::thread::Builder::new().spawn(work).map(|_worker| ())
    }));
    let view = cell
        .transcript(&id)
        .expect("a worker that starts serves the id");
    assert_eq!(view.state, PhoneTranscriptStateView::Ready);
    until("the slot comes back", || cell.saved.in_flight() == 0);
}

#[test]
fn a_path_outside_the_store_is_refused() {
    let outside = tempfile::tempdir().expect("a temp dir outside the worktree");
    let file = outside.path().join("evil.jsonl");
    std::fs::write(&file, line("no")).expect("the outside file");
    let index = file.to_string_lossy().into_owned();
    let cell = Cell::new(&[]);
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión evil".to_owned(),
        workspace: None,
        workspace_key: None,
        modified_ms: 5_000,
        message_count: 1,
    });
    let id = cell.id_of(&index);

    let error = cell.transcript(&id).unwrap_err();
    assert_eq!(error, Refusal::Chat);
    assert_eq!(error.status(), 404);
    assert_eq!(
        cell.opens.load(Ordering::SeqCst),
        0,
        "an outside file is never even opened"
    );
}

/// A symlink inside the store that points outside it is not a session file of it.
///
/// The link is created only where the platform lets an unprivileged process make
/// one (Unix everywhere, Windows with Developer Mode on). Where it cannot be made,
/// the test proves the same refusal through the equivalent lexical case and says
/// so, instead of passing on nothing.
#[test]
fn a_symlink_that_leaves_the_store_is_refused() {
    let cell = Cell::new(&[]);
    let outside = tempfile::tempdir().expect("a temp dir outside the worktree");
    let target = outside.path().join("real.jsonl");
    std::fs::write(&target, line("fuera")).expect("the outside file");
    let project = cell.store().join("--home-me-gentle-desk--");
    std::fs::create_dir_all(&project).expect("the project folder");
    let link = project.join("link.jsonl");
    let linked = symlink(&target, &link);

    let index = if linked {
        link.to_string_lossy().into_owned()
    } else {
        // No symlink available: the same refusal, through a path that climbs out
        // of the store, which the lexical half of the rule refuses.
        format!("{}/../real.jsonl", project.to_string_lossy())
    };
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión link".to_owned(),
        workspace: None,
        workspace_key: None,
        modified_ms: 5_000,
        message_count: 1,
    });
    let id = cell.id_of(&index);

    assert_eq!(cell.transcript(&id).unwrap_err(), Refusal::Chat);
    assert_eq!(
        cell.opens.load(Ordering::SeqCst),
        0,
        "a link out of the store is never even opened"
    );
    assert!(
        !linked || !confined(&cell.store(), &link),
        "the link is out"
    );
}

#[cfg(unix)]
fn symlink(target: &Path, link: &Path) -> bool {
    std::os::unix::fs::symlink(target, link).is_ok()
}

#[cfg(windows)]
fn symlink(target: &Path, link: &Path) -> bool {
    std::os::windows::fs::symlink_file(target, link).is_ok()
}

#[test]
fn an_unarmed_cell_answers_unavailable_instead_of_empty() {
    let saved = Arc::new(Saved::new());
    assert_eq!(
        saved.list(None, None, 0).unwrap_err(),
        Refusal::SavedUnavailable
    );
    assert_eq!(
        Arc::clone(&saved)
            .transcript(&"0".repeat(ID_HEX_LEN), 0)
            .unwrap_err(),
        Refusal::SavedUnavailable
    );
    assert_eq!(Refusal::SavedUnavailable.status(), 503);
}

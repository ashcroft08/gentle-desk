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
/// the file reader, and how many times it was called.
struct Cell {
    saved: Arc<Saved>,
    /// The sessions the index answers with. A test changes it to say the desktop
    /// opened a chat, or deleted a session.
    sessions: Arc<Mutex<Vec<SavedSession>>>,
    /// Every call of the file seam: the count is how many reads really happened.
    reads: Arc<AtomicUsize>,
    _dir: tempfile::TempDir,
}

impl Cell {
    /// A cell over a fresh scratch store, with `sessions` listed and no file on
    /// disk yet.
    fn new(sessions: &[&str]) -> Self {
        Self::over(sessions, |path, _| {
            std::fs::read_to_string(path)
                .map(Some)
                .map_err(|error| error.to_string())
        })
    }

    /// The same over a reader the test names, so a read can be counted, blocked or
    /// failed on purpose.
    fn over(
        sessions: &[&str],
        read: impl Fn(&Path, Language) -> Result<Option<String>, String> + Send + Sync + 'static,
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
        let reads = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&reads);
        let store_for_read = store.clone();
        let read = Arc::new(read);
        saved.arm_files(Arc::new(move || {
            let counter = Arc::clone(&counter);
            let read = Arc::clone(&read);
            Some(Files {
                store: store_for_read.clone(),
                read: Arc::new(move |path: &Path, language: Language| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    read(path, language)
                }),
            })
        }));
        Self {
            saved,
            sessions: shared,
            reads,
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
        let _ = self.saved.list(None).expect("the list answers");
        id_named(&self.saved, path)
    }

    fn list(&self) -> PhoneSavedView {
        let body = self.saved.list(None).expect("the list answers");
        serde_json::from_str(&body).expect("the list is the contract's own shape")
    }

    fn transcript(&self, id: &str) -> Result<PhoneSavedThreadView, Refusal> {
        Arc::clone(&self.saved)
            .transcript(id)
            .map(|body| serde_json::from_str(&body).expect("the transcript is the contract"))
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
    assert_eq!(cell.reads.load(Ordering::SeqCst), 0, "naming reads nothing");

    // A name of the right shape this run never issued.
    let unknown = "0".repeat(ID_HEX_LEN);
    assert_ne!(unknown, known);
    let error = cell.transcript(&unknown).unwrap_err();
    assert_eq!(error, Refusal::Chat);
    assert_eq!(error.status(), 404);
    assert_eq!(error.reason(), "not found");
    assert_eq!(
        cell.reads.load(Ordering::SeqCst),
        0,
        "nothing is read for an unknown name"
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
    assert_eq!(view.dropped, 11, "the rows the window left out");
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
fn a_file_past_the_cap_is_too_long_and_is_never_read() {
    let cell = Cell::new(&["/sessions/huge.jsonl"]);
    let path = cell.write("huge.jsonl", &"x".repeat(SESSION_FILE_MAX_BYTES + 1));
    let index = path.to_string_lossy().into_owned();
    cell.sessions.lock().expect("the index").push(SavedSession {
        path: index.clone(),
        title: "Sesión huge".to_owned(),
        workspace: Some("gentle-desk".to_owned()),
        workspace_key: Some("home/me/gentle-desk".to_owned()),
        modified_ms: 5_000,
        message_count: 1,
    });
    let id = cell.id_of(&index);

    let view = cell
        .transcript(&id)
        .expect("the transcript answers a state");
    assert_eq!(view.state, PhoneTranscriptStateView::TooLong);
    assert!(view.items.is_empty(), "no partial guess is drawn");
    assert_eq!(view.dropped, 0);
    assert_eq!(
        cell.reads.load(Ordering::SeqCst),
        0,
        "a file past the cap is not read at all"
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

    // Present, and the seam cannot read it.
    let failing = Cell::over(&[], |_, _| {
        Err::<Option<String>, String>("permission denied".to_owned())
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
    assert_eq!(failing.reads.load(Ordering::SeqCst), 1, "it was tried");
}

#[test]
fn a_second_tap_on_a_row_that_did_not_move_is_not_parsed_again() {
    let cell = Cell::new(&[]);
    let path = cell.write("same.jsonl", &line("primera"));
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
    let second = cell.transcript(&id).expect("the second tap");
    assert_eq!(first.state, second.state);
    assert_eq!(first.items, second.items, "one parse, one set of rows");
    assert_eq!(first.dropped, second.dropped);
    assert_eq!(
        cell.reads.load(Ordering::SeqCst),
        1,
        "the file was read once for two taps"
    );

    // The file moved: a different size is a different file to the cache, and the
    // next tap reads it again.
    std::fs::write(&path, format!("{}{}", line("primera"), line("segunda")))
        .expect("the file grew");
    let third = cell.transcript(&id).expect("the third tap");
    assert_eq!(
        cell.reads.load(Ordering::SeqCst),
        2,
        "a moved file re-reads"
    );
    assert_eq!(third.items.len(), 2, "and its new row is drawn");
}

#[test]
fn a_read_runs_off_the_request_thread_and_at_most_two_are_in_flight() {
    let gate = Arc::new(Gate::default());
    let waited = Arc::clone(&gate);
    let cell = Cell::over(&[], move |_, _| {
        waited.wait();
        Ok(Some(line("hola")))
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
        std::thread::spawn(move || saved.transcript(&id))
    };
    let second = {
        let saved = Arc::clone(&cell.saved);
        let id = id.clone();
        std::thread::spawn(move || saved.transcript(&id))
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
        cell.reads.load(Ordering::SeqCst),
        0,
        "an outside file is never read"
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
        cell.reads.load(Ordering::SeqCst),
        0,
        "a link out of the store is never read"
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
    assert_eq!(saved.list(None).unwrap_err(), Refusal::SavedUnavailable);
    assert_eq!(
        Arc::clone(&saved)
            .transcript(&"0".repeat(ID_HEX_LEN))
            .unwrap_err(),
        Refusal::SavedUnavailable
    );
    assert_eq!(Refusal::SavedUnavailable.status(), 503);
}

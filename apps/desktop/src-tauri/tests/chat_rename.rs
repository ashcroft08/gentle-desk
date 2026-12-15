//! Renaming a chat (T2): the command's own rules, windowless.
//!
//! What reaches the file is `gentle-backend`'s append, tested there; what this
//! file tests is the rule AROUND it that the command owes the user: a chat whose
//! child is running a turn is not renamed, and every refusal arrives as one line
//! of the pushed slice instead of an error the user cannot see. A fake filesystem
//! answers the append and a fake activity answers the live-child question, so no
//! pi home, child or window is involved.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use gentle_app::ChatId;
use gentle_backend::session_rename::{SessionFiles, Tail, EMPTY_NAME};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::chat_rename::{self, WorkingChats, NO_SESSION, WORKING_CHILD};

const HEADER: &str = r#"{"type":"session","version":3,"id":"s1","timestamp":"2026-01-01T00:00:00.000Z","cwd":"C:\\dev\\p"}"#;
const MESSAGE: &str = r#"{"type":"message","id":"m","timestamp":"2026-01-01T00:01:00.000Z","message":{"role":"user","content":"first chat"}}"#;
const SESSION: &str = "C:\\pi\\sessions\\--dev-p--\\2026_s1.jsonl";

/// The session file's text before any rename.
fn before() -> String {
    format!("{HEADER}\n{MESSAGE}\n")
}

/// The entry a rename must have appended, parsed: its id, parent and timestamp
/// are fresh per run, so what it must be is asserted STRUCTURALLY. The constants
/// before it are the shape pi writes: the header is not a node of the chain and
/// the message is its root, so a node appended here attaches to `m`.
fn appended(text: &str, name: &str, parent: Option<&str>) {
    let last = text.lines().last().expect("the appended line");
    let entry: serde_json::Value = serde_json::from_str(last).expect("the appended line is JSON");
    assert_eq!(
        entry.get("type").and_then(|kind| kind.as_str()),
        Some("session_info"),
        "the line is pi's own `session_info` entry: {entry}"
    );
    assert_eq!(
        entry.get("name").and_then(|value| value.as_str()),
        Some(name),
        "the name the user typed, trimmed and escaped: {entry}"
    );
    assert!(
        entry
            .get("id")
            .and_then(|id| id.as_str())
            .is_some_and(|id| !id.is_empty()),
        "the entry names no id, so it is not a node of the chain: {entry}"
    );
    match parent {
        Some(parent) => assert_eq!(
            entry.get("parentId").and_then(|value| value.as_str()),
            Some(parent),
            "the entry does not attach to the entry before it: {entry}"
        ),
        None => assert_eq!(
            entry.get("parentId"),
            Some(&serde_json::Value::Null),
            "a session with no entry attaches to the chain's root: {entry}"
        ),
    }
    let timestamp = entry
        .get("timestamp")
        .and_then(|value| value.as_str())
        .unwrap_or_else(|| panic!("the entry carries no timestamp: {entry}"));
    assert!(
        gentle_core::time::parse_iso_ms(timestamp).is_some(),
        "not the ISO form pi writes: {timestamp:?}"
    );
}

/// The session files a test holds, in memory, plus how many writes they took.
#[derive(Default)]
struct FakeFiles {
    files: Mutex<HashMap<PathBuf, String>>,
    writes: Mutex<usize>,
}

impl FakeFiles {
    /// The one session file of these tests, already holding `text`.
    fn holding(text: &str) -> Self {
        let files = FakeFiles::default();
        lock(&files.files).insert(PathBuf::from(SESSION), text.to_owned());
        files
    }

    fn text(&self) -> String {
        lock(&self.files)
            .get(&PathBuf::from(SESSION))
            .cloned()
            .unwrap_or_default()
    }

    fn writes(&self) -> usize {
        *lock(&self.writes)
    }
}

impl SessionFiles for FakeFiles {
    fn tail(&self, path: &Path) -> io::Result<Tail> {
        let files = lock(&self.files);
        let text = files
            .get(path)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such session file"))?;
        Ok(gentle_backend::session_rename::tail_of(text))
    }

    fn append(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut files = lock(&self.files);
        let text = files
            .get_mut(path)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such session file"))?;
        text.push_str(std::str::from_utf8(bytes).expect("utf-8 bytes"));
        *lock(&self.writes) += 1;
        Ok(())
    }
}

/// The chats whose child is running a turn, as the app's activity marks them.
struct FakeWork {
    working: Vec<String>,
}

impl FakeWork {
    fn working(session: &str) -> Self {
        Self {
            working: vec![session.to_owned()],
        }
    }

    fn idle() -> Self {
        Self {
            working: Vec::new(),
        }
    }
}

impl WorkingChats for FakeWork {
    fn is_working(&self, session: &str) -> bool {
        self.working.iter().any(|known| known == session)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[test]
fn a_working_chat_is_refused_with_one_notice_and_its_file_is_untouched() {
    let holder = AppStateHolder::default();
    let before_view = holder.view();
    let files = FakeFiles::holding(&before());

    let renamed = chat_rename::rename(
        &holder,
        &files,
        &FakeWork::working(SESSION),
        SESSION,
        "New name",
    );

    assert!(!renamed.written, "nothing was written");
    assert_eq!(files.text(), before(), "the session file is byte for byte");
    assert_eq!(files.writes(), 0, "the append never ran");
    assert_eq!(
        renamed.view.sessions_notice.as_deref(),
        Some(WORKING_CHILD),
        "the reason reaches the user as a notice"
    );
    assert_eq!(
        renamed.view.sessions_revision, before_view.sessions_revision,
        "no list moved"
    );
}

#[test]
fn an_idle_chat_is_renamed_and_the_earlier_notice_goes_away() {
    let holder = AppStateHolder::default();
    holder.note_sessions_problem("an earlier refusal".to_owned());
    assert_eq!(
        holder.view().sessions_notice.as_deref(),
        Some("an earlier refusal")
    );
    let files = FakeFiles::holding(&before());

    let renamed = chat_rename::rename(&holder, &files, &FakeWork::idle(), SESSION, "Season two");

    assert!(
        renamed.written,
        "the command asks for the pass that reads it back"
    );
    let text = files.text();
    assert!(
        text.starts_with(&before()),
        "the bytes the file already held are untouched: {text:?}"
    );
    appended(&text, "Season two", Some("m"));
    assert_eq!(files.writes(), 1, "one write");
    assert_eq!(
        renamed.view.sessions_notice, None,
        "the stale refusal is gone"
    );
}

#[test]
fn a_blank_name_is_refused_with_the_reason_and_the_file_is_untouched() {
    let holder = AppStateHolder::default();
    let files = FakeFiles::holding(&before());

    let renamed = chat_rename::rename(&holder, &files, &FakeWork::idle(), SESSION, "   ");

    assert!(!renamed.written);
    assert_eq!(files.text(), before(), "the session file is byte for byte");
    assert_eq!(
        renamed.view.sessions_notice.as_deref(),
        Some(EMPTY_NAME),
        "the backend's own line is what the user reads"
    );
}

#[test]
fn the_id_the_header_sends_renames_the_file_the_row_names() {
    // The chat header dispatches `foreground_chat`, which is the ChatId text
    // (`session:<path>`), while a sidebar row still sends the bare path. Both
    // name the same session file, so both rename it.
    let holder = AppStateHolder::default();
    let files = FakeFiles::holding(&before());
    let id = ChatId::of_session(SESSION);

    let renamed = chat_rename::rename(
        &holder,
        &files,
        &FakeWork::idle(),
        id.as_str(),
        "Season two",
    );

    assert!(
        renamed.written,
        "the header's id form renames the same file the row's path does"
    );
    let text = files.text();
    assert!(
        text.starts_with(&before()),
        "the bytes the file already held are untouched: {text:?}"
    );
    appended(&text, "Season two", Some("m"));
    assert_eq!(files.writes(), 1, "one write");
    assert_eq!(renamed.view.sessions_notice, None, "nothing to refuse");
}

#[test]
fn the_header_s_id_form_of_a_working_chat_is_still_refused() {
    // The mid-turn rule is about the FILE, so it must hold whichever form the
    // chat arrived in: the id is resolved before the activity is asked.
    let holder = AppStateHolder::default();
    let files = FakeFiles::holding(&before());
    let id = ChatId::of_session(SESSION);

    let renamed = chat_rename::rename(
        &holder,
        &files,
        &FakeWork::working(SESSION),
        id.as_str(),
        "Season two",
    );

    assert!(!renamed.written, "nothing was written");
    assert_eq!(files.text(), before(), "the session file is byte for byte");
    assert_eq!(files.writes(), 0, "the append never ran");
    assert_eq!(
        renamed.view.sessions_notice.as_deref(),
        Some(WORKING_CHILD),
        "the same refusal the row gets"
    );
}

#[test]
fn a_fresh_chat_is_refused_with_words_and_nothing_is_written() {
    // A fresh chat has no session file yet, so there is nothing to append a name
    // to: the user reads why instead of an OS error about a path that does not
    // exist (the header used to send `new-<n>` straight to the disk).
    let holder = AppStateHolder::default();
    let files = FakeFiles::holding(&before());
    let fresh = ChatId::fresh();

    let renamed = chat_rename::rename(
        &holder,
        &files,
        &FakeWork::idle(),
        fresh.as_str(),
        "Season two",
    );

    assert!(!renamed.written, "no file was written");
    assert_eq!(files.text(), before(), "the one session file is untouched");
    assert_eq!(files.writes(), 0, "no append was attempted");
    assert_eq!(
        renamed.view.sessions_notice.as_deref(),
        Some(NO_SESSION),
        "the user reads why a fresh chat cannot be renamed yet"
    );
}

#[test]
fn a_file_that_could_not_be_written_says_so_instead_of_claiming_a_rename() {
    let holder = AppStateHolder::default();
    let files = FakeFiles::default();

    let renamed = chat_rename::rename(&holder, &files, &FakeWork::idle(), SESSION, "New name");

    assert!(!renamed.written);
    let notice = renamed.view.sessions_notice.expect("the disk reason");
    assert!(
        notice.contains("session file could not be written"),
        "got {notice:?}"
    );
    assert_eq!(files.writes(), 0, "the append never ran");
}

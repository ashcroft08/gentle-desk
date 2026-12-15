//! Renaming a chat by appending one `session_info` line to its pi session file
//! (D1(a), T2).
//!
//! No real pi home: a fake filesystem answers the two calls the append needs, so
//! every test says exactly what reached the file. The bytes are read back through
//! the SAME scanner the session list uses (`gentle_core::session::SessionScanner`)
//! and through a real file in a temp directory, which is the only write these
//! tests make.
//!
//! The entry a rename appends is a NODE of pi's session chain, so its `id`,
//! `parentId` and `timestamp` are fresh on every run and read STRUCTURALLY here
//! (`entry` and `parent`) instead of byte for byte: the bytes that must never
//! change are the ones the file already held, and those are still compared
//! exactly.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use gentle_backend::session_rename::{
    self, tail_of, DiskFiles, RenameError, SessionFiles, Tail, EMPTY_NAME,
};
use gentle_core::session::SessionScanner;

const HEADER: &str = r#"{"type":"session","version":3,"id":"s1","timestamp":"2026-01-01T00:00:00.000Z","cwd":"C:\\dev\\p"}"#;
const MESSAGE: &str = r#"{"type":"message","id":"m","timestamp":"2026-01-01T00:01:00.000Z","message":{"role":"user","content":"first chat"}}"#;
/// A name an earlier rename left, as pi keeps it: a node of the chain like the
/// message before it, so the entry this app appends can attach to it.
const OLD_NAME: &str = r#"{"type":"session_info","id":"n1","parentId":"m","timestamp":"2026-01-01T00:02:00.000Z","name":"Old name"}"#;

/// The entry one rename appends, parsed: the file's last line, which the tests
/// read structurally because its id, parent and timestamp are fresh per run.
fn entry_of(text: &str) -> serde_json::Value {
    let last = text.lines().last().expect("the appended line");
    serde_json::from_str(last).expect("the appended line is JSON")
}

/// The members one appended entry must carry, with the name it was given: the
/// node of the chain (an id of its own, the parent it attaches to, an ISO
/// timestamp) and the name the user typed.
fn assert_appended(text: &str, name: &str, parent: Option<&str>) {
    let entry = entry_of(text);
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

/// Whether every entry of `text` is a node of the chain: no entry (but the root)
/// names a parent the file does not hold, and the `session` header names none.
fn assert_one_chain(text: &str) {
    let entries: Vec<serde_json::Value> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("every line is JSON"))
        .collect();
    for (index, entry) in entries.iter().enumerate().skip(1) {
        let parent = entry.get("parentId").and_then(|value| value.as_str());
        if index == 1 {
            assert_eq!(parent, None, "the first entry is the root: {entry}");
            continue;
        }
        assert!(
            parent.is_some_and(|parent| entries
                .iter()
                .any(|other| other.get("id").and_then(|id| id.as_str()) == Some(parent))),
            "entry {index} is off the chain: {entry}"
        );
    }
}

/// The name the session list would read from `text`: the SCANNER's answer, never
/// this file's idea of the line.
fn read_back(text: &str) -> Option<String> {
    let mut scanner = SessionScanner::new();
    for line in text.split('\n') {
        scanner.push_line(line);
    }
    scanner.summary().expect("a valid session file").name
}

/// One in-memory session file, and the calls the append really made.
#[derive(Default)]
struct FakeFiles {
    files: Mutex<HashMap<PathBuf, String>>,
    calls: Mutex<Vec<String>>,
}

impl FakeFiles {
    fn holding(path: &str, text: &str) -> Self {
        let files = FakeFiles::default();
        lock(&files.files).insert(PathBuf::from(path), text.to_owned());
        files
    }

    fn text(&self, path: &str) -> String {
        lock(&self.files)
            .get(&PathBuf::from(path))
            .cloned()
            .unwrap_or_default()
    }

    /// Every call the seam received, in order, as `method:path`.
    fn calls(&self) -> Vec<String> {
        lock(&self.calls).clone()
    }
}

impl SessionFiles for FakeFiles {
    fn tail(&self, path: &Path) -> io::Result<Tail> {
        lock(&self.calls).push(format!("tail:{}", path.display()));
        let files = lock(&self.files);
        let text = files.get(path).ok_or_else(not_found)?;
        Ok(tail_of(text))
    }

    fn append(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        lock(&self.calls).push(format!("append:{}", path.display()));
        let mut files = lock(&self.files);
        let text = files.get_mut(path).ok_or_else(not_found)?;
        text.push_str(std::str::from_utf8(bytes).expect("utf-8 bytes"));
        Ok(())
    }
}

fn not_found() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "no such session file")
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[test]
fn an_empty_or_blank_name_is_refused_and_the_file_is_never_touched() {
    let path = "C:\\pi\\sessions\\--p--\\s1.jsonl";
    let before = format!("{HEADER}\n{MESSAGE}\n");
    let files = FakeFiles::holding(path, &before);

    for blank in ["", "   ", "\t\n"] {
        let error = session_rename::rename_session(&files, Path::new(path), blank)
            .expect_err("a blank name is refused");
        assert_eq!(error, RenameError::EmptyName, "blank {blank:?}");
        assert_eq!(error.to_string(), EMPTY_NAME, "the one line the user reads");
    }

    assert_eq!(files.text(path), before, "not one byte reached the file");
    assert_eq!(
        files.calls(),
        Vec::<String>::new(),
        "a refusal never asks the disk a question"
    );
}

#[test]
fn the_rename_appends_one_session_info_line_and_the_scanner_reads_the_new_name() {
    let path = "C:\\pi\\sessions\\--p--\\s1.jsonl";
    let before = format!("{HEADER}\n{MESSAGE}\n{OLD_NAME}\n");
    let files = FakeFiles::holding(path, &before);
    assert_eq!(read_back(&before).as_deref(), Some("Old name"));

    session_rename::rename_session(&files, Path::new(path), "  Season two  ")
        .expect("the append runs");

    let after = files.text(path);
    assert!(
        after.starts_with(&before),
        "the bytes the file already held are untouched: {after:?}"
    );
    assert_appended(&after, "Season two", Some("n1"));
    assert!(
        after.ends_with('\n'),
        "the appended line ends with a newline"
    );
    assert_eq!(
        after.lines().count(),
        before.lines().count() + 1,
        "exactly one line was added"
    );
    assert_one_chain(&after);
    assert_eq!(
        read_back(&after).as_deref(),
        Some("Season two"),
        "the LATEST session_info wins, so the list shows the new name"
    );
    assert_eq!(
        files.calls(),
        vec![format!("tail:{path}"), format!("append:{path}"),],
        "one question and one write"
    );
}

#[test]
fn a_file_that_does_not_end_with_a_newline_gets_a_line_of_its_own() {
    let path = "C:\\pi\\sessions\\--p--\\s1.jsonl";
    // The last line is complete but the file stops without a newline.
    let before = format!("{HEADER}\n{MESSAGE}");
    let files = FakeFiles::holding(path, &before);

    session_rename::rename_session(&files, Path::new(path), "Cut short").expect("the append runs");

    let after = files.text(path);
    assert!(
        after.starts_with(&format!("{before}\n")),
        "a separator keeps the appended line out of the line that was there: {after:?}"
    );
    assert_appended(&after, "Cut short", Some("m"));
    assert_eq!(
        after.lines().nth(1),
        Some(MESSAGE),
        "the last line of the file is untouched"
    );
    assert_eq!(read_back(&after).as_deref(), Some("Cut short"));
}

#[test]
fn a_missing_session_file_is_reported_and_nothing_is_created() {
    let path = "C:\\pi\\sessions\\--p--\\gone.jsonl";
    let files = FakeFiles::default();

    let error = session_rename::rename_session(&files, Path::new(path), "New name")
        .expect_err("a file that is not there cannot be renamed");

    assert!(
        matches!(error, RenameError::Disk(_)),
        "the reason is the disk's, got {error:?}"
    );
    assert_eq!(files.text(path), "", "no file is created");
    assert_eq!(
        files.calls(),
        vec![format!("tail:{path}")],
        "the write is never attempted"
    );
}

#[test]
fn the_real_filesystem_append_keeps_the_existing_bytes_and_reads_back() {
    let dir = tempfile::tempdir().expect("a temp directory");
    let path: PathBuf = dir.path().join("s1.jsonl");
    let before = format!("{HEADER}\n{MESSAGE}");
    std::fs::write(&path, &before).expect("the session file");

    session_rename::rename_session(&DiskFiles, &path, "Renamed on disk").expect("the append runs");

    let after = std::fs::read_to_string(&path).expect("the session file");
    assert!(
        after.starts_with(&format!("{before}\n")),
        "the existing bytes are kept: {after:?}"
    );
    assert_appended(&after, "Renamed on disk", Some("m"));
    assert_eq!(read_back(&after).as_deref(), Some("Renamed on disk"));

    // The same file renamed again keeps the last name as the latest one, and
    // chains onto the entry the first rename appended.
    let first_id = entry_of(&after)
        .get("id")
        .and_then(|id| id.as_str())
        .expect("the first append named its id")
        .to_owned();
    session_rename::rename_session(&DiskFiles, &path, "And again").expect("the second append");
    let twice = std::fs::read_to_string(&path).expect("the session file");
    assert!(
        twice.starts_with(&after),
        "the bytes the first append left are kept: {twice:?}"
    );
    assert_appended(&twice, "And again", Some(first_id.as_str()));
    assert_eq!(read_back(&twice).as_deref(), Some("And again"));
}

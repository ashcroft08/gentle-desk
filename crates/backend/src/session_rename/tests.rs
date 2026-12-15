//! The rename as pi's own file format sees it: one more NODE of the session's
//! entry chain, not a stray line.
//!
//! A pi session `.jsonl` is a chain of entries: a `session` header and then
//! entries that each carry `id`, `parentId` (the id of the entry before it) and
//! `timestamp`, so the conversation pi rebuilds is the walk from the LAST entry
//! back through `parentId` until the root (`parentId: null`). The recorded pi
//! session `crates/runtime/tests/fixtures/session-profile.jsonl` is that shape,
//! entry after entry: `m1` (parent `null`) -> `c1` (parent `m1`) -> `c2` (parent
//! `c1`), the `custom` entries included, so an entry that is not a message is a
//! node of the chain all the same.
//!
//! That chain is the rule these tests pin. The maintainer's report - «cuando
//! renombro un chat todo su contenido se borra» - is what breaking it looks
//! like: the appended `session_info` was the file's LAST entry and carried no
//! `id` and no `parentId`, so the walk from it reached nothing, the child
//! answered `get_messages` with no message, and `replace_messages` emptied the
//! thread the user was reading (crates/app/src/chats/apply.rs, the
//! `("get_messages", Ok(data))` arm).
//!
//! Nothing here reads a pi home: the file is a real file in the system temp
//! directory, read back with serde_json the way pi parses it.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{iso_from_millis, rename_session, tail_of, DiskFiles, SessionFiles, Tail};

/// The dangling line an older build appended: an entry with no id and no parent,
/// which pi cannot attach to the session.
const DANGLING: &str = r#"{"type":"session_info","name":"Old buggy name"}"#;

/// The `session` header, the shape every pi session file starts with.
const HEADER: &str = r#"{"type":"session","version":3,"id":"s1","timestamp":"2026-01-01T00:00:00.000Z","cwd":"C:\\dev\\p"}"#;
/// The user's turn: the root of the entry chain (`parentId: null`).
const USER_TURN: &str = r#"{"type":"message","id":"m1","parentId":null,"timestamp":"2026-01-01T00:01:00.000Z","message":{"role":"user","content":"a pregunta"}}"#;
/// The reply, chained onto the user's own id.
const REPLY: &str = r#"{"type":"message","id":"m2","parentId":"m1","timestamp":"2026-01-01T00:02:00.000Z","message":{"role":"assistant","content":[{"type":"text","text":"a resposta"}]}}"#;

/// A session file of one exchange, in a directory of the system temp dir that
/// the caller removes with the `TempDir`.
fn session_file() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join("2026_s1.jsonl");
    std::fs::write(&path, format!("{HEADER}\n{USER_TURN}\n{REPLY}\n")).expect("the session file");
    (dir, path)
}

/// Every entry of the file, parsed, oldest first.
fn entries(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("the session file");
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str::<Value>(line).expect("every line is JSON"))
        .collect()
}

/// The `id` each entry carries, when it carries one.
fn id_of(entry: &Value) -> Option<&str> {
    entry.get("id").and_then(Value::as_str)
}

/// The entries pi's walk from the LAST one reaches, newest first: `parentId` by
/// `parentId` until the root, which no id names. An entry that names no parent
/// ends the walk AT ITSELF - which is exactly the break the rename must not
/// leave behind.
fn chain_from_leaf(entries: &[Value]) -> Vec<&Value> {
    let mut walk: Vec<&Value> = Vec::new();
    let mut current = entries.last();
    while let Some(entry) = current {
        if walk.len() > entries.len() {
            panic!("the entry chain never reaches its root: it loops");
        }
        walk.push(entry);
        let Some(parent) = entry.get("parentId").and_then(Value::as_str) else {
            // No parent named: the walk stops here without a root to prove it.
            break;
        };
        current = entries.iter().find(|other| id_of(other) == Some(parent));
    }
    walk
}

/// The texts of the `message` entries pi's walk reaches, oldest first: the
/// conversation a session's child answers `get_messages` with.
fn reachable_texts(entries: &[Value]) -> Vec<String> {
    let mut texts: Vec<String> = chain_from_leaf(entries)
        .into_iter()
        .filter(|entry| entry.get("type").and_then(Value::as_str) == Some("message"))
        .filter_map(|entry| entry.get("message"))
        .filter_map(|message| message.get("content"))
        .map(|content| match content {
            Value::String(text) => text.clone(),
            Value::Array(blocks) => blocks
                .iter()
                .filter_map(|block| block.get("text").and_then(Value::as_str))
                .collect(),
            _ => String::new(),
        })
        .collect();
    texts.reverse();
    texts
}

#[test]
fn the_conversation_is_reachable_from_the_entry_the_rename_appends() {
    let (_dir, path) = session_file();
    let before = entries(&path);
    assert_eq!(
        reachable_texts(&before),
        ["a pregunta", "a resposta"],
        "the file these tests start from is a chain pi can walk"
    );

    rename_session(&DiskFiles, &path, "Ejemplo 1").expect("the append runs");

    let after = entries(&path);
    assert_eq!(
        reachable_texts(&after),
        ["a pregunta", "a resposta"],
        "the rename broke the session's chain: the walk from the appended entry \
         reaches no message, so the child answers an empty history and the desk \
         erases the thread"
    );
}

#[test]
fn the_appended_entry_is_a_node_of_the_chain_like_every_entry_pi_writes() {
    let (_dir, path) = session_file();

    rename_session(&DiskFiles, &path, "Ejemplo 1").expect("the append runs");

    let after = entries(&path);
    let appended = after.last().expect("the appended entry");
    assert_eq!(
        appended.get("type").and_then(Value::as_str),
        Some("session_info"),
        "the line is still pi's own `session_info` entry"
    );
    assert_eq!(
        appended.get("name").and_then(Value::as_str),
        Some("Ejemplo 1"),
        "and it still carries the name the user typed"
    );
    // The three members every entry of a pi session file carries, the recorded
    // `session-profile.jsonl` fixture included.
    assert!(
        id_of(appended).is_some_and(|id| !id.is_empty()),
        "the appended entry names no id, so it is not a node: {appended}"
    );
    assert_eq!(
        appended.get("parentId").and_then(Value::as_str),
        Some("m2"),
        "the appended entry does not continue the chain from the file's last \
         entry: {appended}"
    );
    let timestamp = appended
        .get("timestamp")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("the appended entry carries no timestamp: {appended}"));
    assert!(
        gentle_core::time::parse_iso_ms(timestamp).is_some(),
        "the timestamp is not the ISO form pi writes: {timestamp:?}"
    );
    // Every entry of the file is a node now, the appended one included: no entry
    // may name a parent that the file does not hold, and only the root may name
    // none.
    for (index, entry) in after.iter().enumerate().skip(1) {
        let parent = entry.get("parentId").and_then(Value::as_str);
        if index == 1 {
            assert_eq!(parent, None, "the first entry is the root: {entry}");
            continue;
        }
        assert!(
            parent.is_some_and(|parent| after.iter().any(|other| id_of(other) == Some(parent))),
            "entry {index} names no parent the file holds, so it is off the chain: {entry}"
        );
    }
}

#[test]
fn a_second_rename_continues_the_chain_the_first_one_left() {
    let (_dir, path) = session_file();

    rename_session(&DiskFiles, &path, "Ejemplo 1").expect("the first append");
    let first_id = {
        let after = entries(&path);
        id_of(after.last().expect("the first appended entry"))
            .expect("the first append names its id")
            .to_owned()
    };
    rename_session(&DiskFiles, &path, "Ejemplo 2").expect("the second append");

    let after = entries(&path);
    let appended = after.last().expect("the second appended entry");
    assert_eq!(
        appended.get("parentId").and_then(Value::as_str),
        Some(first_id.as_str()),
        "the second rename did not chain onto the first: {appended}"
    );
    assert_eq!(
        reachable_texts(&after),
        ["a pregunta", "a resposta"],
        "two renames leave the conversation reachable"
    );
}

#[test]
fn the_new_names_are_trimmed_escaped_and_never_collide_with_an_entry_already_there() {
    let (_dir, path) = session_file();

    rename_session(&DiskFiles, &path, r#"  Dice "hola"  "#).expect("the append runs");

    let after = entries(&path);
    let appended = after.last().expect("the appended entry");
    assert_eq!(
        appended.get("name").and_then(Value::as_str),
        Some(r#"Dice "hola""#),
        "a name with quotes is still one line and keeps its words"
    );
    let ids: Vec<&str> = after.iter().filter_map(id_of).collect();
    let fresh = id_of(appended).expect("the appended entry names its id");
    assert_eq!(
        ids.iter().filter(|id| **id == fresh).count(),
        1,
        "an id an entry already has would merge two nodes: {ids:?}"
    );
    assert_eq!(
        after.len(),
        4,
        "one line was added and no existing entry was rewritten"
    );
    assert_eq!(
        std::fs::read_to_string(&path)
            .expect("the session file")
            .lines()
            .nth(1),
        Some(USER_TURN),
        "the file's own bytes are untouched"
    );
}

#[test]
fn renaming_a_chat_an_older_build_detached_repairs_the_conversation() {
    // Every chat the buggy build already renamed ends with the dangling line: no
    // id, no parent. Renaming it again must attach the new entry to the last REAL
    // entry, so the rename itself heals the chat instead of adding a second leaf
    // that reaches nothing.
    let (_dir, path) = session_file();
    std::fs::write(
        &path,
        format!("{HEADER}\n{USER_TURN}\n{REPLY}\n{DANGLING}\n"),
    )
    .expect("the session file the bug leaves behind");
    let before = entries(&path);
    assert_eq!(
        reachable_texts(&before),
        Vec::<String>::new(),
        "the bug: the walk from the dangling line reaches no message"
    );

    rename_session(&DiskFiles, &path, "Ejemplo 1").expect("the append runs");

    let after = entries(&path);
    let appended = after.last().expect("the appended entry");
    assert_eq!(
        appended.get("parentId").and_then(Value::as_str),
        Some("m2"),
        "the rename did not attach to the last REAL entry: {appended}"
    );
    assert!(
        id_of(appended).is_some_and(|id| id != "Old buggy name"),
        "the dangling line was reused as a parent: {appended}"
    );
    assert_eq!(
        reachable_texts(&after),
        ["a pregunta", "a resposta"],
        "the rename did not repair the conversation an older build detached"
    );
}

#[test]
fn a_session_with_no_entry_yet_gets_the_root_as_its_parent() {
    // A file holding only the header: the header is not a node of the chain (the
    // first entry of a pi session names `parentId: null` although the header has
    // an id), so the new entry is the chain's root - and a valid single node.
    let (_dir, path) = session_file();
    std::fs::write(&path, format!("{HEADER}\n")).expect("a session file with no entry");

    rename_session(&DiskFiles, &path, "Primer nombre").expect("the append runs");

    let after = entries(&path);
    assert_eq!(
        after.len(),
        2,
        "the header and the one entry this rename added"
    );
    let appended = after.last().expect("the appended entry");
    assert_eq!(
        appended.get("parentId"),
        Some(&Value::Null),
        "a session with no entry attaches to the root, never to the header: {appended}"
    );
    assert!(
        id_of(appended).is_some_and(|id| !id.is_empty()),
        "and it is still a node with an id of its own: {appended}"
    );
    assert_eq!(
        reachable_texts(&after),
        Vec::<String>::new(),
        "there was no message to reach, and none is invented"
    );
}

#[test]
fn the_tail_skips_every_id_less_line_and_the_header() {
    // The rule the append reads, on its own: an id-less line is never a parent,
    // the header is never a parent, and a file with neither answers the root.
    let with_trailing = format!("{HEADER}\n{USER_TURN}\n{REPLY}\n{DANGLING}\n");
    let tail = tail_of(&with_trailing);
    assert_eq!(
        tail.last_id.as_deref(),
        Some("m2"),
        "the last entry that carries an id is the one before the dangling line"
    );
    assert!(tail.ends_with_newline);

    let header_only = format!("{HEADER}\n");
    assert_eq!(
        tail_of(&header_only).last_id,
        None,
        "the header is not a node"
    );
    assert_eq!(tail_of("").last_id, None, "an empty file names nothing");
    assert!(
        !tail_of("").ends_with_newline,
        "an empty file has no last byte"
    );
    assert_eq!(
        tail_of(&format!("{HEADER}\n{USER_TURN}")),
        Tail {
            ends_with_newline: false,
            last_id: Some("m1".to_owned()),
            trailing_detached: false,
        },
        "a file that stops short of a newline still names its last entry"
    );
}

#[test]
fn the_tail_of_a_large_session_is_found_by_growing_from_the_end() {
    // The repair must not cost a pass over a session that is many MiB: the read
    // starts at the file's end and grows only until the last entry is in hand.
    let (_dir, path) = session_file();
    let filler = format!(
        r#"{{"type":"custom","customType":"filler","id":"f1","parentId":"m2","timestamp":"2026-01-01T00:03:00.000Z","data":"{}"}}"#,
        "x".repeat(300 * 1024)
    );
    std::fs::write(&path, format!("{HEADER}\n{USER_TURN}\n{REPLY}\n{filler}\n"))
        .expect("a session whose last line is larger than one window");

    let tail = DiskFiles.tail(&path).expect("the tail reads");

    assert_eq!(
        tail.last_id.as_deref(),
        Some("f1"),
        "the id of the entry that really is last, found from the end"
    );
    assert!(tail.ends_with_newline);
}

#[test]
fn a_last_entry_longer_than_the_scan_bound_still_names_its_id() {
    let (_dir, path) = session_file();
    let filler = format!(
        r#"{{"type":"custom","customType":"filler","id":"f1","parentId":"m2","timestamp":"2026-01-01T00:03:00.000Z","data":"{}"}}"#,
        "x".repeat(9 * 1024 * 1024)
    );
    std::fs::write(&path, format!("{HEADER}\n{USER_TURN}\n{REPLY}\n{filler}\n"))
        .expect("a session whose last line is larger than the scan bound");
    let tail = DiskFiles.tail(&path).expect("the tail reads");
    assert_eq!(
        tail.last_id.as_deref(),
        Some("f1"),
        "the scan bound must not detach the conversation: {tail:?}"
    );
    rename_session(&DiskFiles, &path, "Ejemplo 1").expect("the append runs");
    let after = entries(&path);
    assert_eq!(
        after
            .last()
            .and_then(|entry| entry.get("parentId"))
            .and_then(Value::as_str),
        Some("f1"),
        "the rename attaches to the last real entry, never a detaching root"
    );
}

#[test]
fn the_timestamp_is_the_iso_form_pi_writes_and_the_parser_reads_it_back() {
    // The form, from a fixed instant: the inverse of the parser the session list
    // already uses, so a timestamp this app writes is one it can read.
    for millis in [0u64, 1, 1_700_000_000_123, 1_767_225_600_000] {
        let text = iso_from_millis(millis);
        assert_eq!(
            gentle_core::time::parse_iso_ms(&text),
            Some(millis),
            "the timestamp {text:?} does not read back"
        );
    }
    assert_eq!(iso_from_millis(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(
        iso_from_millis(1_767_225_600_000),
        "2026-01-01T00:00:00.000Z",
        "a known instant, so a slipped month or a leap year is caught"
    );
}

#[test]
fn the_tail_says_whether_the_last_line_is_the_dangling_one() {
    // The fact the rename command decides on: a file whose LAST line is an entry
    // with no id is one the next rename heals, and a healthy file is not.
    let healthy = format!("{HEADER}\n{USER_TURN}\n{REPLY}\n");
    let healthy_tail = tail_of(&healthy);
    assert!(!healthy_tail.trailing_detached, "{healthy_tail:?}");
    assert_eq!(healthy_tail.last_id.as_deref(), Some("m2"));

    let broken = format!("{HEADER}\n{USER_TURN}\n{REPLY}\n{DANGLING}\n");
    let broken_tail = tail_of(&broken);
    assert!(broken_tail.trailing_detached, "{broken_tail:?}");
    assert_eq!(
        broken_tail.last_id.as_deref(),
        Some("m2"),
        "the dangling line is never the parent"
    );

    assert!(
        !tail_of(&format!("{HEADER}\n")).trailing_detached,
        "a session with no entry yet is not a detached one"
    );
    assert!(!tail_of("").trailing_detached, "neither is an empty file");

    // The same answer from the real disk, which is the one the command reads.
    let (_dir, path) = session_file();
    std::fs::write(&path, &broken).expect("the file the bug leaves behind");
    let read = DiskFiles.tail(&path).expect("the tail reads");
    assert!(read.trailing_detached, "{read:?}");
    assert_eq!(read.last_id.as_deref(), Some("m2"));

    std::fs::write(&path, &healthy).expect("a healthy file");
    let read = DiskFiles.tail(&path).expect("the tail reads");
    assert!(!read.trailing_detached, "{read:?}");
}

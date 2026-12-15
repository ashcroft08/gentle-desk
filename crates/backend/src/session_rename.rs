//! Writing a chat's own name into its pi session file (D1(a), sessions-rename-delete T2).
//!
//! A chat's title is `name.or(first_message)` and `name` is the LATEST
//! `session_info` line of the session file (sessions-m4 S4,
//! [`gentle_core::session::SessionScanner`]). A rename therefore appends one line
//! to the file pi already reads, instead of keeping a name of our own: the
//! terminal and the desk then show the same title (S2), and no path, id or child
//! moves (D1(a)).
//!
//! That line is an ENTRY of pi's session like any other, and pi's session is a
//! CHAIN: every entry carries `id`, `parentId` (the id of the entry before it) and
//! `timestamp`, and the conversation pi rebuilds is the walk from the file's LAST
//! entry back through `parentId` until the root (`parentId: null`). The recorded
//! pi session `crates/runtime/tests/fixtures/session-profile.jsonl` is exactly
//! that, an entry that is not a message included: `m1` (parent `null`) -> `c1`
//! (parent `m1`) -> `c2` (parent `c1`). The `session` header is NOT a node of that
//! chain - the first entry names no parent although the header has an id.
//!
//! A line that names no parent is a leaf of its own, so pi's walk from it reaches
//! no message: that is the bug the maintainer reported («cuando renombro un chat
//! todo su contenido se borra»), because the appended entry is the file's last one
//! and the child then answers `get_messages` with an empty history. A rename
//! therefore appends a NODE: a fresh `id`, `parentId` set to the id of the last
//! entry that carries one, and an ISO `timestamp` - all shaped like the entries pi
//! writes itself. Renaming a chat that an older build left with a dangling line
//! HEALS it, because the new node's parent is the last real entry, not that line.
//!
//! The end of the file is read BACKWARDS, one bounded window at a time: a rename
//! must not cost a pass over a session of many MiB. A file whose last id-bearing
//! entry does not fit in [`TAIL_SCAN_MAX_BYTES`] of its end still gets its id,
//! because the scan then falls back to ONE full pass from the start: a rename is a
//! rare action, and reading the file once beats writing a node that detaches a
//! conversation pi itself reads without any cap.
//!
//! One window is left open and is stated here instead of hidden: the tail is read
//! and then the line is appended, so a child that writes between the two would put
//! an entry the new node does not name after it. The rename's own rule keeps that
//! window shut - a chat whose child is running a turn is REFUSED
//! (`crate::chat_rename`, D2(b)'s rule) and an idle child appends nothing - and a
//! lost race still attaches to a real parent, so everything written before the
//! rename stays reachable. The same residual window the delete flow documents.
//!
//! The append is deliberately the ONLY thing this module does to the file: the
//! existing bytes are never rewritten, never reordered and never normalized. A
//! file whose last line carries no trailing newline gets a separator first, so the
//! new line is its own line, and every line written here ends with a newline -
//! the state pi's own writes leave the file in.
//!
//! The file system is a seam ([`SessionFiles`]) so a test never needs a pi home,
//! and [`DiskFiles`] is the one real implementation.

use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// The one line a user reads when the name is empty or only spaces. Trimming is
/// silent for a name with text in it, because a name is typed with stray spaces
/// around it more often than not.
pub const EMPTY_NAME: &str = "a chat name cannot be empty";

/// The `type` of the first line of a pi session file: the header, which is not an
/// entry of the chain (`parentId` never names it).
const SESSION_HEADER: &str = "session";

/// The `type` of the entry one rename appends.
const SESSION_INFO: &str = "session_info";

/// How much of the file's end the backward scan reads first. pi's own entries are
/// small, so the last id-bearing entry is inside this window for every session
/// that is not one long unbroken line; the scan doubles it only when it finds no
/// id at all.
const TAIL_WINDOW_BYTES: u64 = 64 * 1024;

/// The most the backward scan ever reads: [`gentle_core::chat::SESSION_FILE_MAX_BYTES`],
/// the cap past which the desk draws no row of a session file at all. A file that
/// holds no id in its last 8 MiB answers `None` - `parentId: null` - instead of
/// costing a read of the whole file.
const TAIL_SCAN_MAX_BYTES: u64 = 8 * 1024 * 1024;

/// Why a rename did not reach the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenameError {
    /// The name was empty, or only whitespace.
    EmptyName,
    /// The session file could not be read or written; the message is the OS's.
    Disk(String),
}

impl std::fmt::Display for RenameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyName => f.write_str(EMPTY_NAME),
            Self::Disk(message) => {
                write!(f, "the chat's session file could not be written: {message}")
            }
        }
    }
}

impl std::error::Error for RenameError {}

/// What the end of a session file says: where a new entry attaches, and whether a
/// separator is needed before it.
///
/// [`last_id`](Self::last_id) is the `id` of the LAST entry that carries one,
/// skipping the `session` header and every entry written without an id - the
/// dangling `{"type":"session_info","name":...}` line older builds appended. A file
/// with no entry yet (the header alone, or nothing at all) answers `None`, which is
/// the chain's root: `parentId: null`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tail {
    /// Whether the file's last byte is a newline. `false` for an empty file.
    pub ends_with_newline: bool,
    /// The id the next entry attaches to, or `None` for the chain's root.
    pub last_id: Option<String>,
    /// Whether the file's LAST line is an entry that names no id: the dangling
    /// `session_info` line an older build appended. The rename that follows HEALS
    /// the file, because the entry it appends attaches to the last real entry
    /// instead of to that line - and a child that already loaded this session
    /// holds `undefined` as its leaf, so the caller has to give it a fresh load.
    pub trailing_detached: bool,
}

/// The two calls the append needs from a file: what the end of it says, and one
/// append of bytes at the end. Nothing here creates, truncates or rewrites a
/// file, and a missing file is an error, never a new session.
pub trait SessionFiles {
    /// What the file's end says: its trailing newline, the last entry id and
    /// whether the last line is a dangling entry (see [`Tail`]).
    fn tail(&self, path: &Path) -> io::Result<Tail>;

    /// Appends `bytes` at the end of an EXISTING file and does not create one.
    fn append(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
}

/// The real filesystem: the append the app does to the user's pi data, and the
/// only write of that kind in the whole app.
pub struct DiskFiles;

impl SessionFiles for DiskFiles {
    /// Reads the END of the file backwards: one window of [`TAIL_WINDOW_BYTES`]
    /// normally, doubled while it holds no id, and at most
    /// [`TAIL_SCAN_MAX_BYTES`] of the file. A file whose last id lies further back
    /// than that is read ONCE from the start instead, because writing a node that
    /// detaches the conversation is worse than one pass of a rare action.
    fn tail(&self, path: &Path) -> io::Result<Tail> {
        let mut file = File::open(path)?;
        let length = file.metadata()?.len();
        if length == 0 {
            return Ok(Tail::default());
        }
        let ends_with_newline = byte_at(&mut file, length - 1)? == b'\n';
        let scanned = scan_backwards(&mut file, length)?;
        let trailing_detached = scanned.last_line.as_deref().is_some_and(detached_tail);
        // None with nothing left to read is the chain's root; None with the scan
        // stopped at its bound may hide an id, and that case gets the full pass.
        let last_id = match (scanned.last_id, scanned.bounded) {
            (Some(id), _) => Some(id),
            (None, true) => last_id_forward(path)?,
            (None, false) => None,
        };
        Ok(Tail {
            ends_with_newline,
            last_id,
            trailing_detached,
        })
    }

    fn append(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        // `append` alone creates nothing: without `create`/`create_new` a missing
        // file is `NotFound`, which is exactly what a rename of a chat that is
        // gone must answer. The bytes go out in ONE write, so an append never
        // leaves half a line behind.
        let mut file = OpenOptions::new().append(true).open(path)?;
        file.write_all(bytes)?;
        file.flush()
    }
}

/// What one backward window came to.
struct Scanned {
    /// The id of the last entry that carries one, when it was inside the read.
    last_id: Option<String>,
    /// The file's last non-empty line, when it was inside the read.
    last_line: Option<String>,
    /// The scan stopped at [`TAIL_SCAN_MAX_BYTES`] without an id: one may lie
    /// further back, so the answer is not the chain's root.
    bounded: bool,
}

/// Reads the file's end window by window, newest last, and answers the last entry
/// id it found.
fn scan_backwards(file: &mut File, length: u64) -> io::Result<Scanned> {
    let mut window = TAIL_WINDOW_BYTES.min(length);
    loop {
        let start = length - window;
        // A window that begins inside a line hands the scan half an entry: it is
        // dropped instead of being read as one. One byte before the window is
        // enough to know.
        let cut = start > 0 && byte_at(file, start - 1)? != b'\n';
        file.seek(SeekFrom::Start(start))?;
        let mut buffer = vec![0u8; usize::try_from(window).unwrap_or(usize::MAX)];
        file.read_exact(&mut buffer)?;
        let last_line = last_line_of(&buffer, cut);
        let text = String::from_utf8_lossy(&buffer);
        let mut lines: Vec<&str> = text.lines().collect();
        if cut && !lines.is_empty() {
            lines.remove(0);
        }
        if let Some(id) = lines.into_iter().rev().find_map(parent_id_of) {
            return Ok(Scanned {
                last_id: Some(id),
                last_line,
                bounded: false,
            });
        }
        // Nothing to attach to in what was read: widen, unless there is nothing
        // left to read or the scan reached its bound.
        let wider = window
            .saturating_mul(2)
            .min(length)
            .min(TAIL_SCAN_MAX_BYTES);
        if start == 0 {
            return Ok(Scanned {
                last_id: None,
                last_line,
                bounded: false,
            });
        }
        if wider <= window {
            return Ok(Scanned {
                last_id: None,
                last_line,
                bounded: true,
            });
        }
        window = wider;
    }
}

/// One full pass from the START, for the file whose last id lies past the backward
/// scan's bound: the last entry that names an id wins, and a line that is not
/// UTF-8 is read as the bytes it holds instead of failing the rename.
fn last_id_forward(path: &Path) -> io::Result<Option<String>> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut buffer: Vec<u8> = Vec::new();
    let mut last = None;
    loop {
        buffer.clear();
        if reader.read_until(b'\n', &mut buffer)? == 0 {
            return Ok(last);
        }
        let line = String::from_utf8_lossy(&buffer);
        if let Some(id) = parent_id_of(&line) {
            last = Some(id);
        }
    }
}

/// The byte at `offset`, which the caller has checked is inside the file.
fn byte_at(file: &mut File, offset: u64) -> io::Result<u8> {
    let mut byte = [0u8; 1];
    file.seek(SeekFrom::Start(offset))?;
    file.read_exact(&mut byte)?;
    Ok(byte[0])
}

/// The last non-empty line of one window, `cut` saying the window began inside a
/// line.
fn last_line_of(buffer: &[u8], cut: bool) -> Option<String> {
    let text = String::from_utf8_lossy(buffer);
    let body = text.trim_end_matches(['\n', '\r']);
    if body.is_empty() {
        return None;
    }
    match body.rfind('\n') {
        Some(at) => Some(body[at + 1..].trim_end_matches('\r').to_owned()),
        // No newline in the window: the line is whole only when the window began
        // at the file's start.
        None if cut => None,
        None => Some(body.to_owned()),
    }
}

/// The [`Tail`] of an in-memory session file: the rule [`DiskFiles`] applies to the
/// bytes it reads, over a whole text. Public so the fake seam of a test answers
/// exactly like the disk instead of growing a second copy of the rule.
pub fn tail_of(text: &str) -> Tail {
    Tail {
        ends_with_newline: text.ends_with('\n'),
        last_id: text.lines().rev().find_map(parent_id_of),
        trailing_detached: text
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .is_some_and(detached_tail),
    }
}

/// Whether one line is an entry that names no id - the dangling `session_info` line
/// older builds appended. Such a line is never a parent, and a file that ends with
/// one is a file the next rename HEALS.
fn detached_tail(line: &str) -> bool {
    let Ok(entry) = serde_json::from_str::<serde_json::Value>(line.trim()) else {
        return false;
    };
    let Some(object) = entry.as_object() else {
        return false;
    };
    // A line that is not an entry at all (a truncated write) is not the dangling
    // line this heals either.
    if object.get("type").and_then(|kind| kind.as_str()).is_none()
        || object.get("type").and_then(|kind| kind.as_str()) == Some(SESSION_HEADER)
    {
        return false;
    }
    object
        .get("id")
        .and_then(|id| id.as_str())
        .filter(|id| !id.is_empty())
        .is_none()
}

/// The `id` of one entry that a new entry may attach to, or `None` when the line is
/// not one: blank, not JSON, not an object, the `session` header, or an entry
/// written without an id (the dangling line older builds appended).
fn parent_id_of(line: &str) -> Option<String> {
    let entry: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    let object = entry.as_object()?;
    if object.get("type").and_then(|kind| kind.as_str()) == Some(SESSION_HEADER) {
        return None;
    }
    object
        .get("id")
        .and_then(|id| id.as_str())
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

/// What a rename would attach to, read from the file, with the name's own refusal
/// answered FIRST: a blank name never asks the disk a question.
///
/// Split from [`append_rename`] so a caller can ask a question of its own between
/// the read and the write - the rename command re-reads whether the chat's child
/// started a turn in that gap - without a second implementation of either step.
pub fn rename_target(
    files: &dyn SessionFiles,
    path: &Path,
    name: &str,
) -> Result<Tail, RenameError> {
    require_name(name)?;
    files
        .tail(path)
        .map_err(|error| RenameError::Disk(error.to_string()))
}

/// Appends the `session_info` entry for `name`, attaching to the `tail` the caller
/// read, and changes nothing else about the file.
pub fn append_rename(
    files: &dyn SessionFiles,
    path: &Path,
    name: &str,
    tail: &Tail,
) -> Result<(), RenameError> {
    require_name(name)?;
    let line = rename_line(name.trim(), tail)?;
    files
        .append(path, line.as_bytes())
        .map_err(|error| RenameError::Disk(error.to_string()))
}

/// Appends the new name to the session file at `path`, as one `session_info` entry
/// that continues the file's chain, and changes nothing else about it.
///
/// A blank name is refused BEFORE the file is even looked at, so a refusal is
/// never a half write. The name is trimmed; whatever it holds is escaped as JSON,
/// so a name with a quote in it is still one line.
pub fn rename_session(
    files: &dyn SessionFiles,
    path: &Path,
    name: &str,
) -> Result<(), RenameError> {
    let tail = rename_target(files, path, name)?;
    append_rename(files, path, name, &tail)
}

/// The name a rename may write: trimmed and not empty, refused before any read.
fn require_name(name: &str) -> Result<(), RenameError> {
    if name.trim().is_empty() {
        Err(RenameError::EmptyName)
    } else {
        Ok(())
    }
}

/// The bytes one rename appends: the separator the file needs, the `session_info`
/// entry pi itself writes, and the newline that ends it.
///
/// The entry is a node of the session's chain, never a leaf of its own: `id` is
/// fresh, `parentId` is the last entry the file holds (or `null` for a session
/// that has none), and `timestamp` is the ISO form the other entries carry. That
/// is what keeps the conversation reachable from the file's last entry - and what
/// repairs a chat an older build detached.
fn rename_line(name: &str, tail: &Tail) -> Result<String, RenameError> {
    let quoted =
        serde_json::to_string(name).map_err(|error| RenameError::Disk(error.to_string()))?;
    let parent = match tail.last_id.as_deref() {
        Some(id) => {
            serde_json::to_string(id).map_err(|error| RenameError::Disk(error.to_string()))?
        }
        None => "null".to_owned(),
    };
    let separator = if tail.ends_with_newline { "" } else { "\n" };
    Ok(format!(
        "{separator}{{\"type\":\"{SESSION_INFO}\",\"id\":\"{}\",\"parentId\":{parent},\"timestamp\":\"{}\",\"name\":{quoted}}}\n",
        fresh_id(),
        iso_now()
    ))
}

/// An id for the entry being appended, unique without a dependency: the clock in
/// nanoseconds, this process's id and a counter no two appends of one run share.
/// pi's own entries name uuids; nothing in the chain requires that shape, only that
/// two nodes never share an id.
fn fresh_id() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_nanos())
        .unwrap_or(0);
    format!(
        "info-{nanos:x}-{:x}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

/// The current UTC time in the ISO form pi writes (`YYYY-MM-DDTHH:MM:SS.mmmZ`),
/// built here instead of through a date library so this crate needs no new
/// dependency. The inverse of [`gentle_core::time::parse_iso_ms`].
fn iso_now() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_millis() as u64)
        .unwrap_or(0);
    iso_from_millis(millis)
}

/// [`iso_now`] for one epoch millisecond, UTC.
fn iso_from_millis(millis: u64) -> String {
    let days = i64::try_from(millis / 86_400_000).unwrap_or(0);
    let rest = millis % 86_400_000;
    let (hour, minute, second) = (rest / 3_600_000, (rest / 60_000) % 60, (rest / 1000) % 60);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{:03}Z",
        rest % 1000
    )
}

/// The proleptic Gregorian date of `days` since 1970-01-01 (Howard Hinnant's
/// `civil_from_days`): the inverse of the `days_from_civil` the timestamp parser
/// uses.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

#[cfg(test)]
mod tests;

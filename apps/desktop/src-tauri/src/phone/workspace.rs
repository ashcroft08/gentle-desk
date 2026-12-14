//! The phone's workspace identity (phone-sessions S8): an OPAQUE id for a
//! workspace, and the label the phone draws it with.
//!
//! A workspace is a folder, and its identity is that folder's key - the canonical
//! path the sidebar's own grouping uses ([`gentle_runtime::app_config::folder_key`]).
//! The phone never sees that key: it sees [`id_of`] of it, a stable truncated
//! SHA-256, which is what a chip carries, what the saved list filters by, and
//! what an open chat's card names so the PWA can filter it client-side.
//!
//! Why a hash and not a random name like the sessions': a workspace id has to
//! survive a reload and mean the same thing to the next list, and the folder it
//! names is already disclosed by design - [`label`] is the folder's own name, as
//! the sidebar draws it. So the id is only ever a NAME, never a secret: what it
//! buys is that no path, no separator and no `..` can be written where an id
//! goes, and that two workspaces whose folders share a name still get two.
//!
//! Why `sha2`: the id is a NAME, not a secret (the folder it names is already
//! disclosed by [`label`]), so what matters is that the digest is stable across
//! releases and that its output cannot be read as a path. The crate version
//! (0.10.9) is already locked by this build through `tauri-codegen`, so naming it
//! costs no package - and it replaces a hand-written compression function, which
//! is cryptographic code to review and maintain that one opaque id never
//! justified.

use sha2::{Digest, Sha256};

/// How many hex characters a workspace id is: SHA-256 truncated to its first
/// [`WORKSPACE_ID_BYTES`] bytes.
pub const WORKSPACE_ID_HEX: usize = WORKSPACE_ID_BYTES * 2;

/// How many bytes of the digest an id keeps. 128 bits is far more than the number
/// of workspaces any home has, and short enough to be a comfortable query value.
pub const WORKSPACE_ID_BYTES: usize = 16;

/// The opaque id of one workspace, from its key.
///
/// A key that is empty (a session whose working directory is blank belongs to no
/// workspace) has no id: `None`, so nothing invents a workspace for it.
pub fn id_of(key: &str) -> Option<String> {
    if key.is_empty() {
        return None;
    }
    Some(hex(Sha256::digest(key.as_bytes())))
}

/// A digest as the id spells it: its first [`WORKSPACE_ID_BYTES`] bytes, lowercase
/// hex.
fn hex(digest: impl AsRef<[u8]>) -> String {
    let mut out = String::with_capacity(WORKSPACE_ID_HEX);
    for byte in &digest.as_ref()[..WORKSPACE_ID_BYTES] {
        out.push(HEX[usize::from(byte >> 4)] as char);
        out.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    out
}

/// Whether `id` is shaped like one of the ids [`id_of`] answers: exactly
/// [`WORKSPACE_ID_HEX`] lowercase hex characters, which can hold no separator,
/// no `.` and no path of any kind.
pub fn id_shaped(id: &str) -> bool {
    id.len() == WORKSPACE_ID_HEX
        && id
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// The label the phone draws for a workspace, from the label the sidebar draws
/// (the runtime's own naming rule, which extends a repeated name with the parent
/// segments it takes to tell two folders apart).
///
/// The sidebar joins those segments with a separator; the phone must never carry
/// one, so they are joined with [`SEGMENT_JOIN`] instead. Which segments are
/// needed is the app's decision and stays there - this only decides how they are
/// written where a separator may not appear.
pub fn label(runtime_label: &str) -> String {
    runtime_label.replace(['/', '\\'], SEGMENT_JOIN)
}

/// What two parent segments are joined with in a label: a value that can never be
/// read as a path, and never occurs in one.
pub const SEGMENT_JOIN: &str = " · ";

/// The lowercase hex digits, spelled once.
const HEX: &[u8; 16] = b"0123456789abcdef";

#[cfg(test)]
mod tests;

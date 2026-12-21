//! The phone's read-only files and folders (pwa-parity S10, T10).
//!
//! The phone browses a workspace through opaque workspace ids and RELATIVE
//! names only: no absolute path is ever sent, accepted or answered. Tree and
//! file reads reuse the desktop's own bounded rules
//! ([`crate::workspace_files::tree_of`], [`crate::workspace_files::read_in`]),
//! so the phone sees exactly what the desktop's Cambios explorer sees. Folder
//! browsing is the bounded candidate list for adopting an existing folder: child
//! directory names only, sorted, no symlinked folders, and a relative path that
//! is validated and resolved inside the base.
//!
//! Every relative path this module accepts is bounded to [`MAX_PATH_BYTES`], has
//! no control byte, is not absolute (a root, a drive prefix or a UNC prefix) and
//! carries no `..` segment. Resolution canonicalises both the base and the target
//! and requires the target to stay under the canonical base, so a symlink cannot
//! step outside it.

use std::collections::BinaryHeap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::contract::{PhoneFoldersView, PhoneTreeView, MAX_PHONE_FOLDERS};
use crate::workspace_files::{read_in, tree_of};

/// The longest relative path a phone file or folder request may carry, in bytes.
pub const MAX_PATH_BYTES: usize = 1024;

/// One resolved folder inside a base: the canonical target on disk and the
/// normalized relative path the phone named it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub target: PathBuf,
    pub relative: String,
}

/// The phone's tree answer for the workspace folder at `workspace_path`, or
/// `None` when that folder is not there (or is no longer a folder).
pub fn tree(workspace_path: &str) -> Option<String> {
    let root = canonical_dir(workspace_path)?;
    let (files, truncated) = tree_of(&root);
    serde_json::to_string(&PhoneTreeView { files, truncated }).ok()
}

/// The phone's file answer for one relative `relative` inside `workspace_path`,
/// or `None` for a target the desktop reader refuses (missing, not a file,
/// outside the root). Truncated and binary files are answers with their flags,
/// never refusals for size.
pub fn read(workspace_path: &str, relative: &str) -> Option<String> {
    let root = canonical_dir(workspace_path)?;
    let view = read_in(&root, relative).ok()?;
    serde_json::to_string(&view).ok()
}

/// The phone's bounded child-folder listing for `base_path` plus a relative
/// subpath, or `None` when the base/target is missing, not a directory, or
/// resolves outside the canonical base.
pub fn folders(base_path: &str, relative: &str) -> Option<String> {
    let resolved = resolve_in(Path::new(base_path), relative)?;
    let (folders, truncated) = list_folders(&resolved.target);
    let parent = if resolved.relative.is_empty() {
        None
    } else {
        Some(parent_relative(&resolved.relative).to_owned())
    };
    serde_json::to_string(&PhoneFoldersView {
        path: resolved.relative,
        parent,
        folders,
        truncated,
    })
    .ok()
}

/// The user's home folder path, as the server resolves it for a folder listing
/// or an adopt request that names no workspace id.
pub fn home() -> Option<String> {
    gentle_backend::home::HomeEnv::from_process()
        .user_home
        .map(|path| path.to_string_lossy().into_owned())
}

/// Validates and normalizes one relative path from the phone.
///
/// `allow_base` admits the base itself (an absent, empty or `.` relative path),
/// which the folders route and the adopt action both spell as the base folder.
/// Everything else must be a plain relative name: at most [`MAX_PATH_BYTES`]
/// bytes, no control byte, not absolute or drive-prefixed, and no `..` segment.
/// Backslashes are normalized to `/` and `.`/empty segments are dropped.
pub fn relative_path(raw: &str, allow_base: bool) -> Option<String> {
    if raw.len() > MAX_PATH_BYTES || raw.chars().any(char::is_control) {
        return None;
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return None;
    }
    if is_drive_prefixed(raw) {
        return None;
    }
    let cleaned = raw.replace('\\', "/");
    let mut segments = Vec::new();
    for segment in cleaned.split('/') {
        if segment == ".." {
            return None;
        }
        if segment.is_empty() || segment == "." {
            continue;
        }
        if is_drive_prefixed(segment) {
            return None;
        }
        segments.push(segment);
    }
    if segments.is_empty() {
        return allow_base.then(String::new);
    }
    Some(segments.join("/"))
}

/// Resolves a relative path inside `base` to its canonical target, requiring the
/// target to exist, be a directory, and stay under the canonical base.
pub fn resolve_in(base: &Path, relative: &str) -> Option<Resolved> {
    let canonical_base = fs::canonicalize(base).ok()?;
    if !canonical_base.is_dir() {
        return None;
    }
    let relative = relative_path(relative, true)?;
    let joined = if relative.is_empty() {
        canonical_base.clone()
    } else {
        canonical_base.join(&relative)
    };
    let target = fs::canonicalize(&joined).ok()?;
    if !target.is_dir() || !target.starts_with(&canonical_base) {
        return None;
    }
    Some(Resolved { target, relative })
}

/// Whether `value` is a Windows-style drive prefix (`C:` or `C:...`), refused on
/// every platform so a path that would only be absolute on the computer cannot
/// reach the resolver.
fn is_drive_prefixed(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

pub(super) fn canonical_dir(path: &str) -> Option<PathBuf> {
    let root = fs::canonicalize(path).ok()?;
    root.is_dir().then_some(root)
}

/// The relative parent of one normalized relative path: `a/b` -> `a`, `a` -> ``
/// (the base itself).
fn parent_relative(relative: &str) -> &str {
    relative.rsplit_once('/').map_or("", |(parent, _)| parent)
}

/// Up to [`MAX_PHONE_FOLDERS`] child directory names of `dir`, sorted and without
/// files or symlinked directories. The heap keeps the lexicographically smallest
/// names so the cut list is the prefix of the sorted folder, and `truncated` says
/// more existed.
fn list_folders(dir: &Path) -> (Vec<String>, bool) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (Vec::new(), false);
    };
    let mut kept: BinaryHeap<String> = BinaryHeap::new();
    let mut truncated = false;
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() || !kind.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if kept.len() < MAX_PHONE_FOLDERS {
            kept.push(name);
        } else {
            truncated = true;
            if let Some(mut top) = kept.peek_mut() {
                if name < *top {
                    *top = name;
                }
            }
        }
    }
    let mut folders = kept.into_vec();
    folders.sort();
    (folders, truncated)
}

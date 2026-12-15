//! The app-owned folder for documents the phone uploads (phone-attachments S4;
//! T3): `<roaming app data>/gentle-desk/phone/attachments`.
//!
//! Every security rule of S4 is here:
//!
//! - Files exist ONLY inside this folder, under a server-generated random UUID
//!   and a whitelisted lowercase extension. The phone's display name never
//!   reaches a path.
//! - The folder is created lazily: the first accepted document creates it, and
//!   a server with no documents leaves no folder behind.
//! - A document is written atomically (temporary file in this same folder, then
//!   rename) and owner-only on Unix, through the same writer the phone prefix
//!   uses, and only AFTER every byte and type check passed.
//! - The folder is bounded: at most [`MAX_ATTACHMENT_FILES`] regular files and
//!   [`MAX_ATTACHMENT_TOTAL`] bytes together. A full folder is refused (507),
//!   never evicted: a pending attachment of another message may still name it.
//! - Retention: files whose mtime is older than [`RETENTION`] (7 days) are
//!   deleted on server start and with each accepted document upload. The prune
//!   answers the paths it deleted so the caller can drop any pending reference
//!   to them (T5 F1). The folder is capped at 32 files, so one scan is tiny and
//!   no background thread (and no stop hook) is needed; every upload also sees
//!   retention fresh.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::SystemTime;

use crate::images::DocumentType;

use super::prefix::write_atomic;
use super::upload::RETENTION;

/// The folder name under the phone state dir (`<APPDATA>/gentle-desk/phone`).
pub const ATTACHMENTS_DIR: &str = "attachments";

/// The most files the folder may hold at once (phone-attachments L7, S4).
pub const MAX_ATTACHMENT_FILES: usize = 32;

/// The most bytes the folder may hold together: 200 MiB (phone-attachments S4).
pub const MAX_ATTACHMENT_TOTAL: u64 = 200 * 1024 * 1024;

/// What one document store attempt did: the new file it kept (or why it
/// refused), plus the old files retention deleted on the way in
/// (phone-attachments T5 F1) so the caller can drop pending references even
/// when the new upload is refused.
#[derive(Debug)]
pub struct StoreOutcome {
    /// The new document's file inside the owned folder, or the refusal.
    pub result: Result<PathBuf, AttachmentError>,
    /// The old files the retention deleted before this attempt.
    pub pruned: Vec<PathBuf>,
}

/// Why the folder refused a document or could not keep it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentError {
    /// The folder is at its file count or byte cap (answered 507). Nothing is
    /// evicted and nothing is written.
    Full,
    /// The folder or file could not be created, read or removed (503). The
    /// message carries no path or OS text.
    Unavailable,
}

/// The bounded, owned attachment folder of one phone state directory.
#[derive(Debug)]
pub struct Attachments {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl Attachments {
    /// A store over `dir`; it creates NOTHING until the first document arrives.
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            lock: Mutex::new(()),
        }
    }

    /// The folder this store owns, for tests and diagnostics.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Store one already-validated document atomically under a random UUID name.
    /// The folder is created here, only after the policy check passed. Answers
    /// the new path (or refusal) and the old paths retention deleted on the way
    /// in.
    pub fn store(&self, document: DocumentType, bytes: &[u8]) -> StoreOutcome {
        let _guard = lock(&self.lock);
        let now = SystemTime::now();
        // Retention runs with each accepted document upload (see module docs).
        let pruned = self.prune_locked(now).unwrap_or_default();
        let result = self.store_locked(document, bytes);
        StoreOutcome { result, pruned }
    }

    /// The write half of [`Self::store`], with the lock already held.
    fn store_locked(
        &self,
        document: DocumentType,
        bytes: &[u8],
    ) -> Result<PathBuf, AttachmentError> {
        let weight = bytes.len() as u64;
        let (count, total) = self.usage_locked()?;
        if count >= MAX_ATTACHMENT_FILES || total.saturating_add(weight) > MAX_ATTACHMENT_TOTAL {
            return Err(AttachmentError::Full);
        }
        std::fs::create_dir_all(&self.dir).map_err(|_| AttachmentError::Unavailable)?;
        for _ in 0..8 {
            let name = format!("{}.{}", fresh_uuid()?, document.extension());
            let path = self.dir.join(name);
            if path.exists() {
                continue;
            }
            write_atomic(&path, bytes, "phone attachment")
                .map_err(|_| AttachmentError::Unavailable)?;
            return Ok(path);
        }
        Err(AttachmentError::Unavailable)
    }

    /// Delete every regular file in the folder whose mtime is older than
    /// [`RETENTION`], answering the paths it removed. A missing folder is an
    /// empty folder and creates nothing.
    pub fn prune(&self, now: SystemTime) -> Result<Vec<PathBuf>, AttachmentError> {
        let _guard = lock(&self.lock);
        self.prune_locked(now)
    }

    /// Delete one stored document by path. Only a direct child of this folder is
    /// ever removed: a path outside it is refused without touching disk.
    pub fn remove(&self, path: &Path) -> Result<(), AttachmentError> {
        let _guard = lock(&self.lock);
        if !self.owns(path) {
            return Err(AttachmentError::Unavailable);
        }
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(AttachmentError::Unavailable),
        }
    }

    /// Whether `path` is a direct child of this folder (never a traversal).
    fn owns(&self, path: &Path) -> bool {
        path.parent() == Some(self.dir.as_path())
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| !name.is_empty() && !name.contains(['/', '\\']))
    }

    fn prune_locked(&self, now: SystemTime) -> Result<Vec<PathBuf>, AttachmentError> {
        let entries = match std::fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(AttachmentError::Unavailable),
        };
        let mut removed = Vec::new();
        for entry in entries.flatten() {
            // Never follow a symlink or recurse: only regular files this store
            // could have written are candidates.
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !file_type.is_file() {
                continue;
            }
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            let Ok(modified) = metadata.modified() else {
                continue;
            };
            let old = now
                .duration_since(modified)
                .is_ok_and(|age| age > RETENTION);
            let path = entry.path();
            if old && std::fs::remove_file(&path).is_ok() {
                removed.push(path);
            }
        }
        Ok(removed)
    }

    /// Regular files and their total size in the folder; a missing folder is
    /// empty. Symlinks and folders are not counted and never followed.
    fn usage_locked(&self) -> Result<(usize, u64), AttachmentError> {
        let entries = match std::fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok((0, 0)),
            Err(_) => return Err(AttachmentError::Unavailable),
        };
        let mut count = 0usize;
        let mut total = 0u64;
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !file_type.is_file() {
                continue;
            }
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            count += 1;
            total = total.saturating_add(metadata.len());
        }
        Ok((count, total))
    }
}

/// One random RFC 4122 version-4 UUID from the OS CSPRNG, formatted
/// `xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx`.
fn fresh_uuid() -> Result<String, AttachmentError> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| AttachmentError::Unavailable)?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(36);
    for (at, byte) in bytes.iter().enumerate() {
        if matches!(at, 4 | 6 | 8 | 10) {
            out.push('-');
        }
        out.push(HEX[usize::from(byte >> 4)] as char);
        out.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    Ok(out)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

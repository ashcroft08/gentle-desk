//! The local-file policy of the shell: WHICH path a click on a document named in
//! a reply may hand to the system opener.
//!
//! A reply names paths relative to the chat's folder or as absolute paths. A
//! relative path is resolved against the chat folder and must stay inside it
//! after canonicalization (`..` escapes and symlinks out are refused); an
//! absolute path is accepted as-is. Either way the path must exist, be a file or
//! a folder, carry no control characters, and the opener is called only once the
//! policy accepted it.
//!
//! The opener is passed in (`open_with`), so a test records what would be opened
//! and no program is started by these tests.

use std::path::{Path, PathBuf};

/// Resolves one path of a reply to the absolute path to open, or the reason it
/// may not be opened.
pub fn resolve(path: &str, folder: Option<&str>) -> Result<PathBuf, String> {
    // Control characters are checked BEFORE trimming: `doc.md\n` must not be
    // trimmed into a path the caller never typed.
    if path.chars().any(char::is_control) {
        return Err("a path carrying control characters is not opened".to_owned());
    }
    let raw = path.trim();
    if raw.is_empty() {
        return Err("there is no path to open".to_owned());
    }
    let given = PathBuf::from(raw);
    let absolute = given.is_absolute();
    let base = if absolute {
        None
    } else {
        let folder = folder.unwrap_or("");
        if folder.chars().any(char::is_control) {
            return Err("a chat folder carrying control characters is not used".to_owned());
        }
        let base = folder.trim();
        if base.is_empty() {
            return Err("a relative path needs the chat folder".to_owned());
        }
        Some(PathBuf::from(base))
    };
    let joined = match &base {
        Some(base) => base.join(&given),
        None => given,
    };
    let canonical = joined
        .canonicalize()
        .map_err(|_| "that file or folder does not exist".to_owned())?;
    if let Some(base) = &base {
        let canonical_base = base
            .canonicalize()
            .map_err(|_| "the chat folder is not reachable".to_owned())?;
        if !canonical.starts_with(&canonical_base) {
            return Err("a path outside the chat folder is not opened".to_owned());
        }
    }
    if !canonical.is_file() && !canonical.is_dir() {
        return Err("that path is neither a file nor a folder".to_owned());
    }
    Ok(openable(&canonical))
}

/// The whole rule: the path is checked first and only an accepted path reaches
/// the opener.
pub fn open_with(
    opener: &dyn Fn(&Path) -> Result<(), String>,
    path: &str,
    folder: Option<&str>,
) -> Result<(), String> {
    let resolved = resolve(path, folder)?;
    opener(&resolved)
}

/// Windows canonicalization prefixes paths with `\\?\` (or `\??\`); the system
/// opener takes the ordinary spelling of the same path.
fn openable(canonical: &Path) -> PathBuf {
    let text = canonical.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    if let Some(rest) = text.strip_prefix(r"\??\") {
        return PathBuf::from(rest);
    }
    canonical.to_path_buf()
}

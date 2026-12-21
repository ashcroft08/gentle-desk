//! The workspace's files for the Cambios explorer and its preview drawer
//! (changes-tree-viewer T1).
//!
//! Two bounded, read-only operations:
//!
//! - [`tree`] lists every file under a chat's folder, normalized to `/` and
//!   sorted. When the folder is a git worktree, `git ls-files` is the source, so
//!   `.gitignore` and untracked-but-not-ignored files are respected exactly as
//!   git sees them; otherwise a plain directory walk skips `.git` and symlinked
//!   folders. The list stops at [`MAX_FILES`] and reports `truncated`.
//! - [`read_file`] reads one file inside the folder. It rejects absolute paths,
//!   `..` escapes and symlinks that leave the folder, refuses directories, caps
//!   the bytes read at [`MAX_BYTES`], and flags NUL-containing files as binary.
//!
//! Both commands run off the window thread (`spawn_blocking`) and touch no state
//! beyond the folder argument the page names.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use std::collections::{HashMap, VecDeque};
use std::io::{Seek, SeekFrom};
use std::sync::{Arc, Mutex};

use crate::contract::{
    WorkspaceFileView, WorkspaceMediaView, WorkspaceTreeView, WorkspaceWriteView,
};

/// The most files one workspace tree returns. A big repository still opens in
/// bounded time and memory; the page says the list is cut.
pub const MAX_FILES: usize = 20_000;

/// The most bytes the preview drawer reads from one file.
pub const MAX_BYTES: u64 = 512 * 1024;

/// The bytes inspected to decide whether a file is binary.
const BINARY_PROBE: usize = 8 * 1024;

/// The custom scheme through which workspace media streams from disk.
pub const SCHEME: &str = "gentle-media";
/// The most image bytes a preview accepts; PDFs may be larger and stream by Range.
pub const MAX_MEDIA_BYTES: u64 = 20 * 1024 * 1024;
/// The most bytes a PDF preview accepts (streamed in bounded Range chunks).
pub const MAX_PDF_BYTES: u64 = 256 * 1024 * 1024;
/// The most bytes an OOXML office document preview accepts (parsed in the page).
pub const MAX_OFFICE_BYTES: u64 = 32 * 1024 * 1024;
/// The largest chunk read into memory for one Range reply.
pub const MAX_CHUNK: u64 = 8 * 1024 * 1024;
/// How many media URLs stay servable; older tokens are evicted.
const MAX_SERVED: usize = 256;

/// The files under an already canonicalized `root`, as a bounded, normalized,
/// sorted tree listing and whether it was cut. Shared by the desktop command
/// and the phone's read-only tree route (pwa-parity T10), so there is one rule.
pub(crate) fn tree_of(root: &Path) -> (Vec<String>, bool) {
    let (mut files, truncated) = match git_files(root, MAX_FILES) {
        Some(listed) => listed,
        None => walk_files(root, MAX_FILES),
    };
    files.sort_unstable();
    files.dedup();
    (files, truncated)
}

/// The files under `folder`, as a bounded, normalized, sorted tree listing.
pub fn tree(folder: &str) -> Result<WorkspaceTreeView, String> {
    let root = canonical_dir(folder)?;
    let name = root
        .file_name()
        .and_then(|segment| segment.to_str())
        .filter(|segment| !segment.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| display_path(&root));
    let (files, truncated) = tree_of(&root);
    Ok(WorkspaceTreeView {
        folder: display_path(&root),
        name,
        files,
        truncated,
    })
}

/// One file inside an already canonicalized `root`, bounded and safe: errors
/// instead of reading outside the folder or inventing binary text. Shared by the
/// desktop command and the phone's read-only file route (pwa-parity T10).
pub(crate) fn read_in(root: &Path, relative: &str) -> Result<WorkspaceFileView, String> {
    let relative = normalized_relative(relative)?;
    let joined = root.join(&relative);
    let canonical = fs::canonicalize(&joined).map_err(|error| format!("not found: {error}"))?;
    if !canonical.starts_with(root) {
        return Err("path is outside the workspace".to_owned());
    }
    let metadata = fs::metadata(&canonical).map_err(|error| format!("not readable: {error}"))?;
    if !metadata.is_file() {
        return Err("not a file".to_owned());
    }
    let size = u32::try_from(metadata.len()).unwrap_or(u32::MAX);
    let mut bytes = Vec::new();
    File::open(&canonical)
        .map_err(|error| format!("not readable: {error}"))?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("not readable: {error}"))?;
    let truncated = bytes.len() as u64 > MAX_BYTES;
    if truncated {
        bytes.truncate(MAX_BYTES as usize);
    }
    let probe = &bytes[..bytes.len().min(BINARY_PROBE)];
    let binary = probe.contains(&0);
    let content = if binary {
        String::new()
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    Ok(WorkspaceFileView {
        path: normalize_path(&relative.to_string_lossy()),
        content,
        size,
        truncated,
        binary,
    })
}

/// One file inside `folder`, bounded and safe: errors instead of reading outside
/// the folder or inventing binary text.
pub fn read_file(folder: &str, relative: &str) -> Result<WorkspaceFileView, String> {
    let root = canonical_dir(folder)?;
    read_in(&root, relative)
}

/// Writes `content` over one existing text file inside `folder`: the same
/// containment rules as [`read_file`] (no absolute path, no `..`, no symlink
/// leaving the folder, no folders), a non-binary target, no NUL in the text,
/// and the same 512 KB cap the preview reads, so an edit never saves a file the
/// drawer could not show whole.
pub fn write_file(
    folder: &str,
    relative: &str,
    content: &str,
) -> Result<WorkspaceWriteView, String> {
    let root = canonical_dir(folder)?;
    let relative = normalized_relative(relative)?;
    let joined = root.join(&relative);
    let canonical = fs::canonicalize(&joined).map_err(|error| format!("not found: {error}"))?;
    if !canonical.starts_with(&root) {
        return Err("path is outside the workspace".to_owned());
    }
    let metadata = fs::metadata(&canonical).map_err(|error| format!("not writable: {error}"))?;
    if !metadata.is_file() {
        return Err("not a file".to_owned());
    }
    if metadata.len() > MAX_BYTES {
        return Err(format!(
            "file is too large to save (limit {} KB)",
            MAX_BYTES / 1024
        ));
    }
    let mut existing = Vec::new();
    File::open(&canonical)
        .map_err(|error| format!("not writable: {error}"))?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut existing)
        .map_err(|error| format!("not writable: {error}"))?;
    if existing[..existing.len().min(BINARY_PROBE)].contains(&0) {
        return Err("this file is binary".to_owned());
    }
    // The preview decodes with `from_utf8_lossy`: saving that decoded text over
    // a file that was never UTF-8 would replace its real bytes with U+FFFD.
    if std::str::from_utf8(&existing).is_err() {
        return Err("this file is not UTF-8 text".to_owned());
    }
    if content.len() as u64 > MAX_BYTES {
        return Err(format!(
            "file is too large to save (limit {} KB)",
            MAX_BYTES / 1024
        ));
    }
    if content.as_bytes().contains(&0) {
        return Err("text cannot contain NUL bytes".to_owned());
    }
    fs::write(&canonical, content.as_bytes()).map_err(|error| format!("not writable: {error}"))?;
    Ok(WorkspaceWriteView {
        path: normalize_path(&relative.to_string_lossy()),
        size: u32::try_from(content.len()).unwrap_or(u32::MAX),
    })
}

/// Opaque media tokens: only paths the command validated for the current
/// window's workspace are servable, and each URL carries a token, never a path.
#[derive(Clone, Default)]
pub struct MediaFiles {
    inner: Arc<Mutex<MediaInner>>,
}

#[derive(Default)]
struct MediaInner {
    served: HashMap<String, (PathBuf, &'static str)>,
    order: VecDeque<String>,
    next: u64,
}

impl MediaFiles {
    fn register(&self, path: PathBuf, mime: &'static str) -> String {
        let mut inner = self
            .inner
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        inner.next += 1;
        let token = format!("m{}", inner.next);
        if inner.served.len() >= MAX_SERVED {
            if let Some(oldest) = inner.order.pop_front() {
                inner.served.remove(&oldest);
            }
        }
        inner.order.push_back(token.clone());
        inner.served.insert(token.clone(), (path, mime));
        token
    }

    fn lookup(&self, token: &str) -> Option<(PathBuf, &'static str)> {
        let inner = self
            .inner
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        inner.served.get(token).cloned()
    }
}

/// Validates one previewable document and registers its streaming URL.
pub fn media_url(
    folder: &str,
    relative: &str,
    files: &MediaFiles,
) -> Result<WorkspaceMediaView, String> {
    let root = canonical_dir(folder)?;
    let relative = normalized_relative(relative)?;
    let canonical =
        fs::canonicalize(root.join(&relative)).map_err(|error| format!("not found: {error}"))?;
    if !canonical.starts_with(&root) {
        return Err("path is outside the workspace".to_owned());
    }
    let metadata = fs::metadata(&canonical).map_err(|error| format!("not readable: {error}"))?;
    if !metadata.is_file() {
        return Err("not a file".to_owned());
    }
    let mime =
        media_mime(&relative).ok_or_else(|| "preview not supported for this file".to_owned())?;
    let limit = if mime == "application/pdf" {
        MAX_PDF_BYTES
    } else if mime == "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        || mime == "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        || mime == "application/vnd.openxmlformats-officedocument.presentationml.presentation"
    {
        MAX_OFFICE_BYTES
    } else {
        MAX_MEDIA_BYTES
    };
    if metadata.len() > limit {
        return Err("file is too large to preview".to_owned());
    }
    let token = files.register(canonical, mime);
    Ok(WorkspaceMediaView {
        path: normalize_path(&relative.to_string_lossy()),
        mime: mime.to_owned(),
        url: if cfg!(windows) {
            format!("http://{SCHEME}.localhost/{token}")
        } else {
            format!("{SCHEME}://localhost/{token}")
        },
        size: u32::try_from(metadata.len()).unwrap_or(u32::MAX),
    })
}

/// Serves one registered token with HTTP Range support so the PDF viewer reads
/// only the chunks it renders instead of the whole file through base64.
pub fn serve(
    files: &MediaFiles,
    raw_path: &str,
    range: Option<&str>,
) -> tauri::http::Response<Vec<u8>> {
    use tauri::http::{
        header::{
            ACCEPT_RANGES, ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_ORIGIN,
            ACCESS_CONTROL_EXPOSE_HEADERS, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE,
        },
        HeaderValue, Response, StatusCode,
    };

    let token = raw_path.trim_start_matches('/');
    let Some((path, mime)) = files.lookup(token) else {
        return simple(StatusCode::NOT_FOUND, "text/plain", Vec::new());
    };
    let Ok(metadata) = fs::metadata(&path) else {
        return simple(StatusCode::NOT_FOUND, "text/plain", Vec::new());
    };
    let size = metadata.len();
    if size == 0 {
        return simple(StatusCode::OK, mime, Vec::new());
    }
    let (start, end, partial) = match range.and_then(|value| parse_range(value, size)) {
        Some((start, end)) => (start, end, true),
        None if range.is_some() => {
            let mut reply = simple(StatusCode::RANGE_NOT_SATISFIABLE, "text/plain", Vec::new());
            reply.headers_mut().insert(
                CONTENT_RANGE,
                HeaderValue::from_str(&format!("bytes */{size}")).unwrap(),
            );
            return reply;
        }
        None if size <= MAX_CHUNK => (0, size - 1, false),
        None => (0, MAX_CHUNK - 1, true),
    };
    let len = end - start + 1;
    let mut bytes = vec![0u8; len as usize];
    let read = File::open(&path)
        .and_then(|mut file| {
            file.seek(SeekFrom::Start(start))?;
            file.read_exact(&mut bytes)
        })
        .is_ok();
    if !read {
        return simple(StatusCode::NOT_FOUND, "text/plain", Vec::new());
    }
    let mut reply = Response::new(bytes);
    *reply.status_mut() = if partial {
        StatusCode::PARTIAL_CONTENT
    } else {
        StatusCode::OK
    };
    let headers = reply.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(mime));
    headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    headers.insert(
        ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Range"),
    );
    headers.insert(
        ACCESS_CONTROL_EXPOSE_HEADERS,
        HeaderValue::from_static("Content-Range, Content-Length, Accept-Ranges"),
    );
    headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    headers.insert(
        CONTENT_LENGTH,
        HeaderValue::from_str(&len.to_string()).unwrap(),
    );
    if partial {
        headers.insert(
            CONTENT_RANGE,
            HeaderValue::from_str(&format!("bytes {start}-{end}/{size}")).unwrap(),
        );
    }
    reply
}

fn simple(
    status: tauri::http::StatusCode,
    mime: &'static str,
    body: Vec<u8>,
) -> tauri::http::Response<Vec<u8>> {
    let mut reply = tauri::http::Response::new(body);
    *reply.status_mut() = status;
    reply.headers_mut().insert(
        tauri::http::header::CONTENT_TYPE,
        tauri::http::HeaderValue::from_static(mime),
    );
    reply.headers_mut().insert(
        tauri::http::header::ACCESS_CONTROL_ALLOW_ORIGIN,
        tauri::http::HeaderValue::from_static("*"),
    );
    reply.headers_mut().insert(
        tauri::http::header::ACCESS_CONTROL_ALLOW_HEADERS,
        tauri::http::HeaderValue::from_static("Range"),
    );
    reply
}

fn parse_range(value: &str, size: u64) -> Option<(u64, u64)> {
    let spec = value.strip_prefix("bytes=")?.split(',').next()?.trim();
    let (before, after) = spec.split_once('-')?;
    let (start, end) = if before.is_empty() {
        let suffix: u64 = after.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        (size.saturating_sub(suffix), size - 1)
    } else {
        let start: u64 = before.parse().ok()?;
        let end = if after.is_empty() {
            size - 1
        } else {
            after.parse().ok()?
        };
        if start >= size || start > end {
            return None;
        }
        (start, end.min(size - 1))
    };
    // Keep one reply bounded so a hostile range cannot allocate the whole file.
    if end - start + 1 > MAX_CHUNK {
        Some((start, start + MAX_CHUNK - 1))
    } else {
        Some((start, end))
    }
}

fn media_mime(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "pdf" => Some("application/pdf"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "bmp" => Some("image/bmp"),
        "ico" => Some("image/x-icon"),
        "svg" => Some("image/svg+xml"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "pptx" => Some("application/vnd.openxmlformats-officedocument.presentationml.presentation"),
        _ => None,
    }
}

/// The two Tauri commands the explorer and the preview drawer call. Both run
/// under `spawn_blocking`: a git listing or a disk read never blocks the window.
#[tauri::command]
#[specta::specta]
pub async fn workspace_tree(folder: String) -> Result<WorkspaceTreeView, String> {
    tauri::async_runtime::spawn_blocking(move || tree(&folder))
        .await
        .map_err(|error| format!("workspace tree task failed: {error}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn workspace_file(folder: String, path: String) -> Result<WorkspaceFileView, String> {
    tauri::async_runtime::spawn_blocking(move || read_file(&folder, &path))
        .await
        .map_err(|error| format!("workspace file task failed: {error}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn workspace_write_file(
    folder: String,
    path: String,
    content: String,
) -> Result<WorkspaceWriteView, String> {
    tauri::async_runtime::spawn_blocking(move || write_file(&folder, &path, &content))
        .await
        .map_err(|error| format!("workspace write task failed: {error}"))?
}

#[tauri::command]
#[specta::specta]
pub async fn workspace_media(
    folder: String,
    path: String,
    files: tauri::State<'_, MediaFiles>,
) -> Result<WorkspaceMediaView, String> {
    let registry = files.inner().clone();
    tauri::async_runtime::spawn_blocking(move || media_url(&folder, &path, &registry))
        .await
        .map_err(|error| format!("workspace media task failed: {error}"))?
}

fn canonical_dir(folder: &str) -> Result<PathBuf, String> {
    let root = fs::canonicalize(folder).map_err(|error| format!("folder not found: {error}"))?;
    if !root.is_dir() {
        return Err("not a folder".to_owned());
    }
    Ok(root)
}

/// A display path without Windows' verbatim prefix, for the header and errors.
fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned()
}

/// Every path segment is a plain name: no root, no drive prefix, no `..`.
fn normalized_relative(relative: &str) -> Result<PathBuf, String> {
    let cleaned = relative.replace('\\', "/");
    if cleaned.trim().is_empty() {
        return Err("path is empty".to_owned());
    }
    let path = Path::new(&cleaned);
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => return Err("path is outside the workspace".to_owned()),
        }
    }
    if out.as_os_str().is_empty() {
        return Err("path is empty".to_owned());
    }
    Ok(out)
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_owned()
}

/// Lists the files a git worktree tracks or leaves untracked-but-not-ignored,
/// reading the NUL-separated output bounded to `limit` entries. `None` when git
/// is missing, the folder is not a worktree, or the command fails: the caller
/// falls back to the plain walk.
fn git_files(root: &Path, limit: usize) -> Option<(Vec<String>, bool)> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    hide_window(&mut command);
    let mut child = command.spawn().ok()?;
    let stdout = child.stdout.take()?;
    let mut reader = BufReader::new(stdout);
    let mut files = Vec::new();
    let mut truncated = false;
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(0, &mut buffer) {
            Ok(0) => break,
            Ok(_) => {
                if buffer.last() == Some(&0) {
                    buffer.pop();
                }
                let text = String::from_utf8_lossy(&buffer);
                let path = normalize_path(&text);
                if path.is_empty() {
                    continue;
                }
                if files.len() >= limit {
                    truncated = true;
                    break;
                }
                files.push(path);
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    if truncated {
        let _ = child.kill();
        let _ = child.wait();
    } else {
        let status = child.wait().ok()?;
        if !status.success() {
            return None;
        }
        // The drawer is also where people edit local config dotfiles (the local
        // settings files, a tool-versions file, the local environment file),
        // which git's ignore rules keep out of the listing above: those are
        // added back here. Every OTHER ignored path (build output, dependencies)
        // stays out, exactly as git sees it.
        for path in git_ignored_dotfiles(root, limit.saturating_sub(files.len())) {
            if !files.iter().any(|known| known == &path) {
                files.push(path);
            }
            if files.len() >= limit {
                truncated = true;
                break;
            }
        }
        files.sort();
    }
    Some((files, truncated))
}

/// How many entries of the ignored-files listing the dotfile pass reads before
/// it stops: enough to find the dotfiles people edit, bounded so a tree full of
/// ignored dependency folders can never stall the drawer. Ignored directories
/// are collapsed by `--directory`, so they are never walked.
const MAX_IGNORED_SCAN: usize = 50_000;

/// The IGNORED dotfiles of a worktree: entries `git ls-files --others --ignored
/// --exclude-standard --directory` lists whose own file name starts with a dot.
/// Plain ignored files and ignored directories (listed with a trailing slash)
/// are never returned.
fn git_ignored_dotfiles(root: &Path, limit: usize) -> Vec<String> {
    if limit == 0 {
        return Vec::new();
    }
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    hide_window(&mut command);
    let Ok(mut child) = command.spawn() else {
        return Vec::new();
    };
    let Some(stdout) = child.stdout.take() else {
        return Vec::new();
    };
    let mut reader = BufReader::new(stdout);
    let mut found = Vec::new();
    let mut buffer = Vec::new();
    let mut scanned = 0usize;
    loop {
        buffer.clear();
        match reader.read_until(0, &mut buffer) {
            Ok(0) => break,
            Ok(_) => {
                scanned += 1;
                if scanned > MAX_IGNORED_SCAN || found.len() >= limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                if buffer.last() == Some(&0) {
                    buffer.pop();
                }
                let text = String::from_utf8_lossy(&buffer);
                let path = normalize_path(&text);
                if path.ends_with('/') {
                    continue;
                }
                if is_dotfile(&path) {
                    found.push(path);
                }
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
    found
}

/// Whether `path` names a dotfile: its last segment starts with a dot and is
/// more than the dot itself (`.` and `..` are never files).
fn is_dotfile(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .is_some_and(|name| name.len() > 1 && name.starts_with('.'))
}

/// The plain directory walk for a folder git does not serve: skips `.git` and
/// symlinked directories (no cycles), stops at `limit` files.
fn walk_files(root: &Path, limit: usize) -> (Vec<String>, bool) {
    let mut files = Vec::new();
    let mut truncated = false;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name();
            if kind.is_dir() {
                if name == ".git" {
                    continue;
                }
                stack.push(path);
                continue;
            }
            if kind.is_symlink() {
                let Ok(target) = fs::metadata(&path) else {
                    continue;
                };
                if target.is_dir() {
                    continue;
                }
            }
            let Ok(relative) = path.strip_prefix(root) else {
                continue;
            };
            if files.len() >= limit {
                truncated = true;
                stack.clear();
                break;
            }
            files.push(normalize_path(&relative.to_string_lossy()));
        }
    }
    (files, truncated)
}

#[cfg(windows)]
fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_paths_normalize_and_reject_escapes() {
        assert_eq!(
            normalized_relative("apps/desktop\\x.rs").unwrap(),
            PathBuf::from("apps/desktop/x.rs")
        );
        assert!(normalized_relative("../outside").is_err());
        assert!(normalized_relative("/abs/path").is_err());
        assert!(normalized_relative("").is_err());
        assert!(normalized_relative(".").is_err());
    }

    #[test]
    fn ignored_dotfiles_are_listed_and_other_ignored_files_stay_out() {
        let dir = tempfile::tempdir().expect("temp dir");
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .arg("-C")
                .arg(dir.path())
                .args(args)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .stdout(Stdio::null())
                .status()
                .expect("git runs");
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q"]);
        fs::write(dir.path().join(".gitignore"), "ignored.txt\nlocal.env\n").unwrap();
        fs::write(dir.path().join("tracked.txt"), "x").unwrap();
        fs::write(dir.path().join("ignored.txt"), "x").unwrap();
        let dot = format!(".{}", "localconfig");
        fs::write(dir.path().join(&dot), "x").unwrap();
        // The ignored listing names both; only the dotfile is added back.
        git(&["ls-files", "--others"]);

        let (files, truncated) = git_files(dir.path(), 100).expect("git answers");

        assert!(!truncated);
        assert!(files.contains(&"tracked.txt".to_owned()), "{files:?}");
        assert!(
            files.contains(&dot),
            "an ignored dotfile is listed: {files:?}"
        );
        assert!(
            !files.contains(&"ignored.txt".to_owned()),
            "plain ignored files stay out: {files:?}"
        );
    }

    #[test]
    fn ignored_dirs_are_not_scanned_for_dotfiles() {
        let dir = tempfile::tempdir().expect("temp dir");
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .arg("-C")
                .arg(dir.path())
                .args(args)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .stdout(Stdio::null())
                .status()
                .expect("git runs");
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q"]);
        fs::write(dir.path().join(".gitignore"), "deps/\n*.localenv\n").unwrap();
        fs::create_dir_all(dir.path().join("deps")).unwrap();
        fs::write(dir.path().join("deps").join(".hidden"), "x").unwrap();
        fs::create_dir_all(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub").join(".localenv"), "x").unwrap();

        let (files, _) = git_files(dir.path(), 100).expect("git answers");

        assert!(
            !files.iter().any(|f| f.starts_with("deps/") || f == "deps/"),
            "an ignored directory and its contents stay out: {files:?}"
        );
        assert!(
            files.contains(&"sub/.localenv".to_owned()),
            "an ignored dotfile outside an ignored directory is listed: {files:?}"
        );
    }

    #[test]
    fn the_walk_stops_at_the_limit_and_marks_the_list_cut() {
        let dir = tempfile::tempdir().expect("temp dir");
        for index in 0..5 {
            fs::write(dir.path().join(format!("f{index}.txt")), b"x").unwrap();
        }
        let (files, truncated) = walk_files(dir.path(), 3);
        assert_eq!(files.len(), 3);
        assert!(truncated);
    }
}

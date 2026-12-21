//! Full-text search inside the open workspace (workspace-search T1).
//!
//! One bounded, read-only operation: [`search`] walks the workspace folder,
//! skipping hidden entries and the common build/dependency directories, reads
//! bounded text files and returns literal, case-insensitive matches with their
//! relative path, 1-based line and character column, and a trimmed snippet
//! bounded in characters. Caps on scanned files, matched files, matches per
//! file and total matches keep the walk bounded; `truncated` reports when a cap
//! cut the result.
//!
//! Nothing here writes to the workspace. The folder must be an absolute path
//! with no `..` component, and every candidate file is canonicalized and must
//! stay inside the canonical root before it is opened, so symlinks cannot
//! escape the workspace.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use crate::contract::{WorkspaceSearchMatchView, WorkspaceSearchView};

/// The most matches one search returns.
pub const MAX_MATCHES: usize = 200;

/// The most files with a match one search returns.
pub const MAX_FILES: usize = 100;

/// The most matches returned from one file.
pub const MAX_MATCHES_PER_FILE: usize = 25;

/// The most files one search inspects.
pub const MAX_SCANNED_FILES: usize = 2_000;

/// The largest file one search reads.
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// The most characters a snippet carries.
pub const MAX_SNIPPET_CHARS: usize = 160;

#[derive(Debug, Clone, Copy)]
struct Limits {
    max_matches: usize,
    max_files: usize,
    max_file_matches: usize,
    max_scanned_files: usize,
    max_snippet_chars: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_matches: MAX_MATCHES,
            max_files: MAX_FILES,
            max_file_matches: MAX_MATCHES_PER_FILE,
            max_scanned_files: MAX_SCANNED_FILES,
            max_snippet_chars: MAX_SNIPPET_CHARS,
        }
    }
}

/// The matches of one search on an already-canonical workspace root, without the
/// display folder: what the phone's path-free projection reuses (pwa-parity S10,
/// T11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceSearchResult {
    /// Matches found, bounded by the search caps.
    pub matches: Vec<WorkspaceSearchMatchView>,
    /// How many matches `matches` carries.
    pub count: u32,
    /// The search stopped at a cap before finishing: the list is cut.
    pub truncated: bool,
}

/// Searches `folder` for the literal `query`, case-insensitively.
pub fn search(folder: &str, query: &str) -> Result<WorkspaceSearchView, String> {
    let root = canonical_root(folder)?;
    let folder = display_path(&root);
    let result = search_canonical(&root, query);
    Ok(WorkspaceSearchView {
        folder,
        matches: result.matches,
        count: result.count,
        truncated: result.truncated,
    })
}

/// Searches an ALREADY-CANONICAL workspace root for the literal `query`,
/// case-insensitively, returning the matches without the desktop's display
/// folder. Callers that hold only an opaque workspace id (the phone) use this so
/// the same desktop rule and caps do the work and no absolute path leaves here.
pub fn search_canonical(root: &Path, query: &str) -> WorkspaceSearchResult {
    search_in(root, query, Limits::default())
}

fn canonical_root(folder: &str) -> Result<PathBuf, String> {
    let raw = Path::new(folder);
    if raw.as_os_str().is_empty() {
        return Err("folder is empty".to_owned());
    }
    if !raw.is_absolute() {
        return Err("folder must be an absolute path".to_owned());
    }
    if raw
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err("path is outside the workspace".to_owned());
    }
    let root = fs::canonicalize(raw).map_err(|error| format!("folder not found: {error}"))?;
    if !root.is_dir() {
        return Err("not a folder".to_owned());
    }
    Ok(root)
}

fn search_in(root: &Path, query: &str, limits: Limits) -> WorkspaceSearchResult {
    let needle = fold_text(query.trim());
    if needle.is_empty() {
        return WorkspaceSearchResult {
            matches: Vec::new(),
            count: 0,
            truncated: false,
        };
    }
    let (mut candidates, mut truncated) = collect_files(root, limits.max_scanned_files);
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    let total_candidates = candidates.len();
    let mut matches = Vec::new();
    let mut matched_files = 0usize;

    for (index, (relative, path)) in candidates.into_iter().enumerate() {
        if matches.len() >= limits.max_matches || matched_files >= limits.max_files {
            truncated = truncated || index < total_candidates;
            break;
        }
        let Ok(canonical) = fs::canonicalize(&path) else {
            continue;
        };
        if !canonical.starts_with(root) {
            continue;
        }
        let Ok(metadata) = fs::metadata(&canonical) else {
            continue;
        };
        if !metadata.is_file() || metadata.len() > MAX_FILE_BYTES {
            continue;
        }
        let Some(bytes) = read_bounded(&canonical, MAX_FILE_BYTES) else {
            continue;
        };
        if bytes.contains(&0) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        let mut file_matches = 0usize;
        let mut reached_end = false;
        for (line_index, raw_line) in text.split('\n').enumerate() {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            let positions = match_positions(line, &needle);
            if positions.is_empty() {
                continue;
            }
            if file_matches == 0 && matched_files >= limits.max_files {
                truncated = true;
                reached_end = true;
                break;
            }
            for origin in positions {
                if matches.len() >= limits.max_matches || file_matches >= limits.max_file_matches {
                    truncated = true;
                    reached_end = true;
                    break;
                }
                matches.push(WorkspaceSearchMatchView {
                    path: relative.clone(),
                    line: u32::try_from(line_index + 1).unwrap_or(u32::MAX),
                    column: u32::try_from(origin + 1).unwrap_or(u32::MAX),
                    snippet: snippet_for(line, origin, limits.max_snippet_chars),
                });
                file_matches += 1;
            }
            if reached_end {
                break;
            }
        }
        if file_matches > 0 {
            matched_files += 1;
        }
        if reached_end {
            break;
        }
        if matches.len() >= limits.max_matches || matched_files >= limits.max_files {
            if index + 1 < total_candidates {
                truncated = true;
            }
            break;
        }
    }

    let count = u32::try_from(matches.len()).unwrap_or(u32::MAX);
    WorkspaceSearchResult {
        matches,
        count,
        truncated,
    }
}

fn collect_files(root: &Path, limit: usize) -> (Vec<(String, PathBuf)>, bool) {
    let mut files = Vec::new();
    let mut truncated = false;
    let mut stack = vec![root.to_path_buf()];
    'walk: while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|entry| entry.file_name());
        let mut dirs = Vec::new();
        for entry in entries {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                if is_hidden(&name) || is_ignored_dir(&name) {
                    continue;
                }
                dirs.push(path);
                continue;
            }
            if kind.is_symlink() {
                let Ok(target) = fs::metadata(&path) else {
                    continue;
                };
                if target.is_dir() || !target.is_file() {
                    continue;
                }
            } else if !kind.is_file() {
                continue;
            }
            if is_hidden(&name) {
                continue;
            }
            if files.len() >= limit {
                truncated = true;
                break 'walk;
            }
            let Ok(relative) = path.strip_prefix(root) else {
                continue;
            };
            files.push((normalize_path(&relative.to_string_lossy()), path));
        }
        for dir in dirs.into_iter().rev() {
            stack.push(dir);
        }
    }
    (files, truncated)
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

fn is_ignored_dir(name: &str) -> bool {
    matches!(
        name,
        "node_modules" | "target" | "dist" | "build" | "out" | "venv" | "__pycache__"
    )
}

fn read_bounded(path: &Path, max: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(max + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > max {
        return None;
    }
    Some(bytes)
}

fn fold_text(text: &str) -> String {
    let mut folded = String::new();
    for ch in text.chars() {
        for lower in ch.to_lowercase() {
            folded.push(lower);
        }
    }
    folded
}

fn fold_line(line: &str) -> (String, Vec<usize>) {
    let mut folded = String::new();
    let mut origins = Vec::new();
    for (index, ch) in line.chars().enumerate() {
        for lower in ch.to_lowercase() {
            folded.push(lower);
            origins.push(index);
        }
    }
    (folded, origins)
}

/// The 0-based character positions where `needle` (already folded) occurs in
/// `line`, case-insensitively, without overlap.
fn match_positions(line: &str, needle: &str) -> Vec<usize> {
    let (folded, origins) = fold_line(line);
    let mut positions = Vec::new();
    let mut start = 0usize;
    while start < folded.len() {
        let Some(found) = folded[start..].find(needle) else {
            break;
        };
        let byte = start + found;
        let folded_index = folded[..byte].chars().count();
        if let Some(&origin) = origins.get(folded_index) {
            positions.push(origin);
        }
        start = byte + needle.len();
    }
    positions
}

fn snippet_for(line: &str, match_char: usize, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let chars: Vec<char> = line.chars().collect();
    let leading = chars.iter().take_while(|ch| ch.is_whitespace()).count();
    let trailing = chars
        .iter()
        .rev()
        .take_while(|ch| ch.is_whitespace())
        .count();
    let total = chars.len();
    if total <= leading + trailing {
        return String::new();
    }
    let trimmed = &chars[leading..total - trailing];
    if trimmed.len() <= max_chars {
        return trimmed.iter().collect();
    }
    let relative_match = match_char
        .saturating_sub(leading)
        .min(trimmed.len().saturating_sub(1));
    let window = max_chars.saturating_sub(2).max(1);
    let start = relative_match
        .saturating_sub(window / 3)
        .min(trimmed.len().saturating_sub(window));
    let end = (start + window).min(trimmed.len());
    let mut out = String::new();
    if start > 0 {
        out.push('…');
    }
    for ch in &trimmed[start..end] {
        out.push(*ch);
    }
    if end < trimmed.len() {
        out.push('…');
    }
    if out.chars().count() > max_chars {
        out = out.chars().take(max_chars).collect();
    }
    out
}

fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned()
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_owned()
}

#[tauri::command]
#[specta::specta]
pub async fn workspace_search(
    folder: String,
    query: String,
) -> Result<WorkspaceSearchView, String> {
    tauri::async_runtime::spawn_blocking(move || search(&folder, &query))
        .await
        .map_err(|error| format!("workspace search task failed: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn small_limits() -> Limits {
        Limits {
            max_matches: 20,
            max_files: 10,
            max_file_matches: 5,
            max_scanned_files: 50,
            max_snippet_chars: 80,
        }
    }

    fn run(dir: &Path, query: &str, limits: Limits) -> WorkspaceSearchView {
        let root = canonical_root(dir.to_str().expect("utf8 root")).expect("root");
        let result = search_in(&root, query, limits);
        WorkspaceSearchView {
            folder: display_path(&root),
            matches: result.matches,
            count: result.count,
            truncated: result.truncated,
        }
    }

    #[test]
    fn finds_literal_matches_with_relative_paths_and_trimmed_snippets() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::create_dir_all(dir.path().join("src")).unwrap();
        fs::write(
            dir.path().join("src/app.ts"),
            "  const needle = 1;\n// nothing here\nneedle again\n",
        )
        .unwrap();
        fs::write(dir.path().join("readme.md"), "Needle in the readme\n").unwrap();

        let view = search(dir.path().to_str().unwrap(), "needle").unwrap();
        assert_eq!(view.count, 3);
        assert!(!view.truncated);
        assert_eq!(view.matches.len(), 3);

        let app: Vec<_> = view
            .matches
            .iter()
            .filter(|m| m.path == "src/app.ts")
            .collect();
        assert_eq!(app.len(), 2);
        assert_eq!(app[0].line, 1);
        assert_eq!(app[0].column, 9);
        assert_eq!(app[0].snippet, "const needle = 1;");
        assert_eq!(app[1].line, 3);
        assert_eq!(app[1].column, 1);
        assert_eq!(app[1].snippet, "needle again");

        let readme = view
            .matches
            .iter()
            .find(|m| m.path == "readme.md")
            .expect("readme match");
        assert_eq!(readme.line, 1);
        assert_eq!(readme.column, 1);
        assert_eq!(readme.snippet, "Needle in the readme");
    }

    #[test]
    fn matches_case_insensitively_and_reports_each_occurrence() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::write(dir.path().join("a.txt"), "Alpha ALPHA alpha\n").unwrap();

        let view = run(dir.path(), "alpha", small_limits());
        assert_eq!(view.matches.len(), 3);
        assert_eq!(view.matches[0].column, 1);
        assert_eq!(view.matches[1].column, 7);
        assert_eq!(view.matches[2].column, 13);
    }

    #[test]
    fn counts_columns_and_case_folding_in_unicode_characters() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::write(dir.path().join("u.txt"), "ñandú CAFÉ\n").unwrap();

        let view = run(dir.path(), "café", small_limits());
        assert_eq!(view.matches.len(), 1);
        assert_eq!(view.matches[0].line, 1);
        assert_eq!(view.matches[0].column, 7);
        assert_eq!(view.matches[0].snippet, "ñandú CAFÉ");

        let second = run(dir.path(), "Ú", small_limits());
        assert_eq!(second.matches.len(), 1);
        assert_eq!(second.matches[0].column, 5);
    }

    #[test]
    fn skips_hidden_and_common_build_or_dependency_directories() {
        let dir = tempfile::tempdir().expect("temp dir");
        let ignored = [
            ".hidden",
            ".git",
            "node_modules",
            "target",
            "dist",
            "build",
            ".next",
            "out",
            ".venv",
            "venv",
            "__pycache__",
        ];
        for name in ignored {
            let path = dir.path().join(name);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("match.txt"), "needle\n").unwrap();
        }
        fs::write(dir.path().join(".env"), "needle\n").unwrap();
        fs::create_dir_all(dir.path().join("src")).unwrap();
        fs::write(dir.path().join("src/ok.txt"), "needle\n").unwrap();

        let view = run(dir.path(), "needle", small_limits());
        assert_eq!(view.matches.len(), 1);
        assert_eq!(view.matches[0].path, "src/ok.txt");
    }

    #[test]
    fn skips_binary_and_oversized_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::write(dir.path().join("bin.dat"), b"needle\0hidden").unwrap();
        let mut big = vec![b'a'; (MAX_FILE_BYTES as usize) + 1];
        big[..6].copy_from_slice(b"needle");
        fs::write(dir.path().join("big.txt"), &big).unwrap();
        fs::write(dir.path().join("ok.txt"), "needle\n").unwrap();

        let view = run(dir.path(), "needle", small_limits());
        assert_eq!(view.matches.len(), 1);
        assert_eq!(view.matches[0].path, "ok.txt");
        assert!(!view.truncated);
    }

    #[test]
    fn caps_matches_per_file_files_scanned_files_and_snippets() {
        let dir = tempfile::tempdir().expect("temp dir");
        for name in ["a.txt", "b.txt", "c.txt"] {
            fs::write(dir.path().join(name), "needle\nneedle\nneedle\n").unwrap();
        }

        let per_file = run(
            dir.path(),
            "needle",
            Limits {
                max_file_matches: 2,
                max_matches: 20,
                max_files: 10,
                max_scanned_files: 50,
                max_snippet_chars: 80,
            },
        );
        assert_eq!(per_file.matches.len(), 2);
        assert!(per_file.truncated);

        let max_matches = run(
            dir.path(),
            "needle",
            Limits {
                max_file_matches: 5,
                max_matches: 4,
                max_files: 10,
                max_scanned_files: 50,
                max_snippet_chars: 80,
            },
        );
        assert_eq!(max_matches.matches.len(), 4);
        assert!(max_matches.truncated);

        let max_files = run(
            dir.path(),
            "needle",
            Limits {
                max_file_matches: 5,
                max_matches: 20,
                max_files: 1,
                max_scanned_files: 50,
                max_snippet_chars: 80,
            },
        );
        assert_eq!(max_files.matches.len(), 3);
        assert_eq!(max_files.matches[0].path, "a.txt");
        assert!(max_files.truncated);

        let scanned = run(
            dir.path(),
            "needle",
            Limits {
                max_file_matches: 5,
                max_matches: 20,
                max_files: 10,
                max_scanned_files: 1,
                max_snippet_chars: 80,
            },
        );
        assert_eq!(scanned.matches.len(), 3);
        assert_eq!(scanned.matches[0].path, "a.txt");
        assert!(scanned.truncated);

        let long = dir.path().join("long.txt");
        fs::write(
            &long,
            format!("{}needle{}\n", "x".repeat(100), "y".repeat(100)),
        )
        .unwrap();
        let cut = run(
            dir.path(),
            "needle",
            Limits {
                max_file_matches: 5,
                max_matches: 20,
                max_files: 10,
                max_scanned_files: 50,
                max_snippet_chars: 20,
            },
        );
        let match_line = cut.matches.iter().find(|m| m.path == "long.txt").unwrap();
        assert!(match_line.snippet.chars().count() <= 20);
        assert!(match_line.snippet.contains("needle"));
    }

    #[test]
    fn rejects_relative_escaping_and_non_folder_paths() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(search("../outside", "needle").is_err());
        assert!(search("relative/folder", "needle").is_err());
        let file = dir.path().join("file.txt");
        fs::write(&file, "needle\n").unwrap();
        assert_eq!(
            search(file.to_str().unwrap(), "needle").unwrap_err(),
            "not a folder"
        );
        let escaping = format!("{}/../outside", dir.path().display());
        assert!(search(&escaping, "needle").is_err());
    }

    #[test]
    fn empty_and_whitespace_queries_answer_no_matches() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::write(dir.path().join("a.txt"), "needle\n").unwrap();
        for query in ["", "   "] {
            let view = search(dir.path().to_str().unwrap(), query).unwrap();
            assert!(view.matches.is_empty());
            assert_eq!(view.count, 0);
            assert!(!view.truncated);
        }
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_directories_do_not_loop() {
        let dir = tempfile::tempdir().expect("temp dir");
        let real = dir.path().join("real");
        fs::create_dir(&real).unwrap();
        fs::write(real.join("a.txt"), "needle\n").unwrap();
        std::os::unix::fs::symlink(&real, dir.path().join("loop")).unwrap();

        let view = run(dir.path(), "needle", small_limits());
        assert_eq!(view.matches.len(), 1);
        assert_eq!(view.matches[0].path, "real/a.txt");
    }

    #[cfg(windows)]
    #[test]
    fn symlinked_directories_do_not_loop() {
        let dir = tempfile::tempdir().expect("temp dir");
        let real = dir.path().join("real");
        fs::create_dir(&real).unwrap();
        fs::write(real.join("a.txt"), "needle\n").unwrap();
        if std::os::windows::fs::symlink_dir(&real, dir.path().join("loop")).is_err() {
            return;
        }

        let view = run(dir.path(), "needle", small_limits());
        assert_eq!(view.matches.len(), 1);
        assert_eq!(view.matches[0].path, "real/a.txt");
    }
}

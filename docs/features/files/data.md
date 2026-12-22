---
title: Files — data
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/workspace_files.rs
  - apps/desktop/src-tauri/src/workspace_search.rs
  - apps/desktop/src-tauri/src/contract.rs
  - apps/desktop/src/panel/file-cache.ts
  - apps/desktop/src/panel/file-drafts.ts
  - apps/desktop/src/panel/file-target.ts
verified: 33cd203
status: current
---

# Files — data

## Entity diagram

See [files-data.d2](files-data.d2).

## Data dictionary

### Workspace tree (`WorkspaceTreeView`)

| Field | Type | Meaning |
| --- | --- | --- |
| `folder` | string | Display path of the workspace folder |
| `name` | string | Last segment of that folder |
| `files` | string[] | Relative paths normalized with `/`, sorted, deduped |
| `truncated` | bool | More files than `MAX_FILES` = 20,000 |

When the folder is a git worktree, `git ls-files` is the source; otherwise a
plain walk skips `.git` and symlinked folders (`workspace_files.rs::tree_of`).

### Workspace file (`WorkspaceFileView`)

| Field | Type | Meaning |
| --- | --- | --- |
| `path` | string | Requested path, normalized with `/` |
| `content` | string | UTF-8 lossy text; empty when `binary` |
| `size` | u32 | Real byte size, saturated to u32 |
| `truncated` | bool | Read stopped at `MAX_BYTES` = 512 KiB; only the head is present |
| `binary` | bool | NUL byte in the first `BINARY_PROBE` = 8 KiB |

Refusals: absolute path, `..`, symlink leaving the folder, missing path,
directory, unreadable file.

### Save (`WorkspaceWriteView`)

| Field | Type | Meaning |
| --- | --- | --- |
| `path` | string | Normalized path written |
| `size` | u32 | Bytes written |

A save refuses: non-file, more than 512 KiB, NUL in target or text, non-UTF-8
target, content over 512 KiB.

### Media preview (`WorkspaceMediaView`)

| Field | Type | Meaning |
| --- | --- | --- |
| `path` | string | Normalized relative path |
| `mime` | string | PDF, OOXML or image MIME |
| `url` | string | Opaque `gentle-media` URL (token, never a path) |
| `size` | u32 | Byte size |

Limits: images `MAX_MEDIA_BYTES` = 20 MiB, PDF `MAX_PDF_BYTES` = 256 MiB,
OOXML `MAX_OFFICE_BYTES` = 32 MiB, range chunk `MAX_CHUNK` = 8 MiB; up to
`MAX_SERVED` = 256 tokens stay servable (oldest evicted).

### Code search (`WorkspaceSearchView`, `WorkspaceSearchMatchView`)

| Field | Type | Meaning |
| --- | --- | --- |
| `folder` | string | Searched folder display path |
| `matches[].path` | string | Relative path normalized with `/` |
| `matches[].line` | u32 | 1-based line of the match |
| `matches[].column` | u32 | 1-based Unicode character column |
| `matches[].snippet` | string | Trimmed line snippet, max `MAX_SNIPPET_CHARS` = 160 |
| `count` | u32 | Matches returned |
| `truncated` | bool | A cap cut the list |

Caps: `MAX_MATCHES` = 200, `MAX_FILES` = 100, `MAX_MATCHES_PER_FILE` = 25,
`MAX_SCANNED_FILES` = 2,000, `MAX_FILE_BYTES` = 1 MiB. Skips files over the size
cap, NUL/binary files, hidden entries, and `node_modules`, `target`, `dist`,
`build`, `out`, `venv`, `__pycache__` and symlinked folders.

### Web-side caches

| Data | Shape | Bounds | File |
| --- | --- | --- | --- |
| Open file cache | `FileCacheEntry{file, media, mediaError, eol, mode, scrollTop, editorScrollTop, find}` keyed `folder\0path` | `FILE_CACHE_MAX_ENTRIES` = 6, `FILE_CACHE_MAX_CHARS` = 4,000,000 | `file-cache.ts` |
| Unsaved drafts | text per `folder\0path` | `MAX_DRAFT_ENTRIES` = 40, `MAX_DRAFT_CHARS` = 2,000,000 (newest kept past cap) | `file-drafts.ts` |
| Drawer tabs | `{path, line}` in open order + active path | dedupe by path; drawer closes when last tab closes | `file-tabs.ts` |
| Editor prefs (input) | `markdown_view`, `font_size`, `tab_size`, `word_wrap`, `highlight_limit_kb` | see [../settings/data.md](../settings/data.md) | `settings/prefs.ts` |

`parseFileTarget` accepts line, line:column and hash-line suffixes;
`workspaceAbsolutePath` rejects control chars, absolute relative parts, drive
mismatches and `..` before building an absolute path for copy/open.

## Open questions

- None.

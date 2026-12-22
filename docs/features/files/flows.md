---
title: Files — flows
owner: gentle-desk
sources:
  - apps/desktop/src/panel/ChangesTab.svelte
  - apps/desktop/src/panel/FileDrawer.svelte
  - apps/desktop/src/panel/file-content.svelte.ts
  - apps/desktop/src/panel/file-content-ops.ts
  - apps/desktop/src/panel/file-target.ts
  - apps/desktop/src/panel/WorkspaceSearch.svelte
  - apps/desktop/src-tauri/src/workspace_files.rs
  - apps/desktop/src-tauri/src/workspace_search.rs
verified: 07f2ea2
status: current
---

# Files — flows

## Open a file, search hit or link target

Opening from the tree, a code-search match, or a markdown/link target
(`path:line` or `#Lline`) updates the shell's open drawer tab and calls
`workspace_file` (text) or `workspace_media` (PDF/image/OOXML); a line target
reveals that line and marks a search hit. See [flow-open-file.d2](flow-open-file.d2).

Failure paths: refused path or missing file answers `error{reason}` and the
drawer says so; a media over its cap is refused before any token is registered.

## Edit and save

The editor works on LF text and restores the file's original line ending on
save (`splitEol`/`joinEol`). Save calls `workspace_write_file` with the full
text; on success the base text, cache entry and tree refresh are updated. See
[flow-save-file.d2](flow-save-file.d2).

Failure paths: a save refusal (too large, binary, non-UTF-8, outside folder)
leaves the draft untouched and shows the reason; closing or switching loses
nothing because drafts live in the LRU until saved or discarded.

## Refresh

Window focus, visibility change and a successful save bump the shell's
`refreshToken`; the explorer reloads its listing and the active file reloads
from disk unless an unsaved draft or cached view takes precedence
(`shell-state.svelte.ts`, `file-content.svelte.ts`).

## Open questions

- None.

---
title: Files
owner: gentle-desk
sources:
  - apps/desktop/src/panel/File*.svelte
  - apps/desktop/src/panel/FindBar.svelte
  - apps/desktop/src/panel/MarkdownDocument.svelte
  - apps/desktop/src/panel/PdfView.svelte
  - apps/desktop/src/panel/OfficeDocument.svelte
  - apps/desktop/src/panel/office-*.ts
  - apps/desktop/src/panel/file-*.ts
  - apps/desktop/src/panel/workspace-*.ts
  - apps/desktop/src/panel/WorkspaceSearch.svelte
  - apps/desktop/src/panel/ChangesTab.svelte
  - apps/desktop/src/panel/ChangesTree.svelte
  - apps/desktop/src/panel/changes-rows.ts
  - apps/desktop/src/panel/FileDrawer.svelte
  - apps/desktop/src-tauri/src/workspace_files.rs
  - apps/desktop/src-tauri/src/workspace_search.rs
verified: 71401c2
status: current
---

# Files

The files feature is the workspace explorer and the lateral file drawer: a
bounded file tree of the foreground workspace with change marks, a full-text
code search, and a tabbed viewer/editor for individual workspace files. It is
read-mostly: the one write is saving an existing text file back from the editor,
with the same containment, size and binary rules as the read.

## Who uses it

The desktop user browsing the foreground chat's workspace, reviewing changed
files, searching code, previewing documents and editing small text files.
Changed-file counts and the explorer tree come from the status panel
([../panel/README.md](../panel/README.md)); the phone offers a read-only subset
of the same tree/file/search rules (see [../../phone-access.md](../../phone-access.md)).

## Components

See [components.d2](components.d2).

| Component | Source | Role |
| --- | --- | --- |
| Workspace explorer | `panel/ChangesTab.svelte`, `ChangesTree.svelte`, `changes-rows.ts`, `file-tree.ts`, `tree-copy.ts` | Bounded tree from Rust, 26 px virtualized rows, change dots, local file-name filter, Files \| Code switch, branch/totals footer. |
| Code search | `panel/WorkspaceSearch.svelte`, `workspace-search.ts` | Debounced (200 ms) literal search grouped by file; opening a match opens the preview at path and line. |
| File drawer | `panel/FileDrawer.svelte`, `FileTabs.svelte`, `FileHeader.svelte`, `FileModeToggle.svelte`, `FindBar.svelte`, `file-tabs.ts`, `file-target.ts` | Multi-tab drawer: open/focus/close tabs, path line targets, in-file find, copy absolute path, open externally. At narrow drawer widths the preview header wraps (title keeps a 64 px floor, toolbar controls never shrink) so the actions stay visible. |
| Preview / editor | `panel/MarkdownDocument.svelte`, `FilePlainBody.svelte`, `FileBinaryBody.svelte`, `FileMedia.svelte`, `PdfView.svelte`, `OfficeDocument.svelte`, `office-*.ts`, `FileEditor.svelte` | Markdown render, highlighted plain text, binary notice, images/PDF over `gentle-media` (Range), local OOXML preview, editor with preview/edit/split modes. |
| Drawer state | `panel/file-content.svelte.ts`, `file-content-ops.ts`, `file-cache.ts`, `file-drafts.ts`, `file-find*.ts`, `file-modes.ts` | Per-path bounded LRU cache and draft LRU, loading/saving state, EOL preservation, find state. |
| Rust file ops | `apps/desktop/src-tauri/src/workspace_files.rs` | `tree` (git-aware or walk, 20k cap), `read_file` (512 KiB cap, binary probe), `write_file` (existing UTF-8 text only, 512 KiB cap), tokenized media serving over `gentle-media`. |
| Rust search | `apps/desktop/src-tauri/src/workspace_search.rs` | Bounded literal, case-insensitive workspace search with skip lists and caps. |

## External dependencies and contracts

- **Tauri IPC** — `workspace_tree`, `workspace_file`, `workspace_write_file`,
  `workspace_media`, `workspace_search`, `open_path`, `pick_files`; see
  [../../api/ipc-contract.md](../../api/ipc-contract.md).
- **Media scheme** — `gentle-media` streams registered files with HTTP Range;
  PDFs up to 256 MiB, office up to 32 MiB, images up to 20 MiB; opaque tokens,
  never paths.
- **Workspace folder** — every path is relative to the foreground chat's
  folder and canonicalized/checked to stay inside it.
- Containers: [../architecture/c4-containers.md](../../architecture/c4-containers.md).

## Documents in this folder

- [data.md](data.md) — tree/file/search/media views, cache and draft limits.
- [states.md](states.md) — file load/save state, modes, drafts, listing/search states.
- [flows.md](flows.md) — open a file or search hit, edit and save, refresh.

## Open questions

- None.

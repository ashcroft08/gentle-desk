---
title: Files — states
owner: gentle-desk
sources:
  - apps/desktop/src/panel/file-content-ops.ts
  - apps/desktop/src/panel/file-content.svelte.ts
  - apps/desktop/src/panel/file-cache.ts
  - apps/desktop/src/panel/file-tabs.ts
  - apps/desktop/src/panel/workspace-search.ts
  - apps/desktop/src/panel/ChangesTab.svelte
  - apps/desktop/src/panel/file-modes.ts
verified: 6ec87e4
status: current
---

# Files — states

## File load state (`FileState`, `file-content-ops.ts`)

| State | Fields | Meaning |
| --- | --- | --- |
| `loading` | — | Read in flight |
| `error` | `reason` | Read refused; reason worded by the page |
| `ready` | `file: WorkspaceFileView` | File read (text, binary or truncated flags) |

| Transition | Trigger / guard | Code |
| --- | --- | --- |
| `loading` → `ready` | `workspace_file` (or media for PDF/image/office) answers ok | `file-content.svelte.ts::readFile` |
| `loading` → `error` | read answers a refusal | `applyReadFailure` (`file-content-ops.ts`) |
| `ready` → `loading` | Refresh token, focus reload of active file, or path change | `beginLoad` |
| cached `ready` | Tab switched back: LRU hit restores file, media, mode, scroll, find | `restoreCached` |

## Save state (`SaveState`)

| State | Meaning |
| --- | --- |
| `idle` | No save yet / edited after a save |
| `saving` | Write in flight |
| `saved` | Write landed; base text updated, draft dropped if clean, cache entry updated |
| `error` | Write refused; `reason` shown |

A save is available only when `canEditFile(path, file)`: not binary, not
truncated, not media, not office (`file-modes.ts`). Editing clears `saved` back
to `idle`; a `discardDraft` restores base text and drops the draft.

## File modes (`FileMode`)

`preview` | `edit` | `split`. Split exists only for markdown
(`FileModeToggle.svelte`). A freshly loaded markdown file opens in the
`markdown_view` preference; a cached tab keeps the mode the user left it in.
Preview of edited text updates after a 150 ms debounce while in `split`
(`file-content.svelte.ts`).

## Drafts

`buffer === base` means clean: the draft is dropped from the LRU. Any other text
is kept per `folder\0path` so switching files, previewing or closing the drawer
does not lose typed text; a save or discard drops it.

## Drawer tabs (`file-tabs.ts`)

Open or focus dedupes by path and replaces the target line; selecting keeps
order; closing the active tab selects the next neighbour or previous one; closing
the last tab closes the drawer and refocuses the tree row. A chat or folder
change clears tabs (`shell-state.svelte.ts`).

## Listing and search states

- Explorer listing: `idle | loading | ready{files, truncated} | failed` per folder,
  cached in memory until refreshed (`ChangesTab.svelte`).
- File filter: `no-folder | loading | failed | no-matches | no-files | rows`
  (`ChangesTree.svelte`).
- Code search (`SearchState`): `idle | loading{query} | failed{query, reason} |
  ready{query, matches, count, truncated}`; debounce 200 ms
  (`workspace-search.ts`).

## Open questions

- None.

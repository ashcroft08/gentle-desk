# Sidebar: collapse all workspace folders

An icon in the sidebar header that folds every workspace group at once, persisted like the per-row fold.

## Specs

- S1: «agreguemos el icono para contraer todas las carpetas» — the sidebar header gains a collapse-all button beside the new-workspace control, with tooltip and accessible name "Collapse all folders" / "Contraer todas las carpetas" (the mockup the user attached shows the equivalent button: a stacked-squares-minus icon with the tooltip «Contraer carpetas en el Explorador»).
- S2: Collapsing all folds every workspace the sidebar lists, including workspaces derived only from sessions (they are added to the config folded, the same rule as one row's fold), and the fold is remembered in the app config so it survives the run.
- S3: The icon is drawn in the house icon set (`icons/shapes.ts`) with the existing stroke style, and the button dispatches the collapse-all intent through the bridge (no direct `invoke`).

## Tasks

- T1 (S2) inline: contract `UiIntent::CollapseAllWorkspaces`, `workspace::collapse_all`, bridge wiring, Rust tests, bindings regenerated. Commit: -
- T2 (S1, S3) inline: icon, sidebar copy (EN/ES), header button, tests. Commit: -

## Log

- L1 (2026-12-18, maintainer, verbatim): «agreguemos el icono para contraer todas las carpetas»
- L2 (2026-12-18, implementation): T1 `UiIntent::CollapseAllWorkspaces` + `workspace::collapse_all` (folds every tree workspace incl. session-derived ones, one config edit, no write when already folded) + `tests/collapse_all.rs` (3 tests) + regenerated bindings; T2 icon `collapse-all` in `icons/shapes.ts`, `collapseAll` copy EN/ES, header button in `SidebarHeader.svelte`, `SidebarHeader.test.ts` (3 tests). Verification: PASS by gentle-ai-verify (no blockers). Added regression probes for nested `..` traversal, folder control characters and DOM href injection after the review.

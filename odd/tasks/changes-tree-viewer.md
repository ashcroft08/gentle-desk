# changes-tree-viewer: branch footer, workspace file tree, file preview drawer

The maintainer asked to move the git branch from the composer (next to the folder)
into the right-hand "Cambios" panel, redesigned as a workspace file explorer:
workspace name, search, tree of files with change dots, footer with the branch and
the change totals, and a file click that opens the file in a lateral drawer like
an agent thread. The implementation must be solid, well optimized and visually
polished, not a quick patch.

## Specs (verbatim)

- S1: "antes a lado de la carpeta estaba la rama de git, crees que en diseño esta bien eso? porque pensaba eliminar eso y mejor hacer asi en el panel de la derecha donde dice cambios mejor eliminar eso y poner algo como esto [Image #2] se ve la rama, los cambios y los archivos, ademas si se le da algun archivo abrir en un panel como se abre cuando se abre un agente, que pienas de eso"
- S2: "para implementar lo que te dije, no quiero algo rapido de implementar, quiero algo solido y optimizado de forma correcto, y por ultimo que visualmente se vea bien"

## Tasks

- T1 (S1): Rust workspace file API - bounded, gitignore-aware file index and safe bounded file reader - exposed through the Tauri contract with tests.
- T2 (S1, S2): Changes panel becomes a workspace file explorer (header, search, lazy/virtualized tree with change dots, branch + totals footer); the branch chip leaves the composer.
- T3 (S1, S2): Clicking a file opens a lateral file preview drawer (like the agent thread) with line numbers, loading/error/binary/truncated states, Escape/close and focus return.
- T4 (S2): Full verification - Rust and frontend suites, svelte-check, build, and independent verification.

## Log

- L1: "antes a lado de la carpeta estaba la rama de git, crees que en diseño esta bien eso? porque pensaba eliminar eso y mejor hacer asi en el panel de la derecha donde dice cambios mejor eliminar eso y poner algo como esto [Image #2] se ve la rama, los cambios y los archivos, ademas si se le da algun archivo abrir en un panel como se abre cuando se abre un agente, que pienas de eso"
- L2: "para implementar lo que te dije, no quiero algo rapido de implementar, quiero algo solido y optimizado de forma correcto, y por ultimo que visualmente se vea bien"
- L3 (evidence, 2026-12-19): verified. Frontend `npm run check` 0 errors, `npm test` 2825 passed (318 files), `npm run build` OK; Rust `cargo test -p gentle-app` and `cargo test -p gentle-desk-app` pass (contract and phone bindings regenerated). Workspace file API lives in `apps/desktop/src-tauri/src/workspace_files.rs` (bounded 20k listing, gitignore-aware via git, fallback walk, safe bounded 512 KB read with path containment). Cambios explorer: `panel/ChangesTab.svelte`, `panel/file-tree.ts`, `panel/tree-copy.ts`; preview drawer: `panel/FileDrawer.svelte` wired in `App.svelte` with Escape/focus return; branch chip removed from `composer/Composer.svelte` and drawn in the Cambios footer.

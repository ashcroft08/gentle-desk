# Live update notice: re-check without restarting the app

Branch: `fix/update-live` (from `main` after 0.13.1). Desktop app (`apps/desktop`).

## Specs

- **S1 (verbatim):** "otra cosa arreglemos lo de la actualizacion de la app porque debo cerrar la app de escritorio y volverla abrir para que me salga eso de actualizar"
  The update available notice must appear while the app stays open: the app re-checks for updates on window focus/visibility and on a periodic interval (not only once at startup), keeping the existing quiet failure, single-flight (no overlapping checks), and once offered, the install/retry flow unchanged. Existing startup behavior and tests stay honest.

## Tasks

- T1 — S1 — Re-check updates on window focus/visibility + interval in App (plugin updater), single-flight and quiet failure; tests — route: worker — commit: 903c74e

## Log

- L1 (verbatim user request):
  otra cosa arreglemos lo de la actualizacion de la app porque debo cerrar la app de escritorio y volverla abrir para que me salga eso de actualizar
- L2 (evidence diagnosis): App banner trigger is a one-shot `$effect` on mount (`apps/desktop/src/App.svelte:161-169`) calling `findUpdate()` (`src/update/plugin.ts:58-61` -> `@tauri-apps/plugin-updater` `check()` once; `checkForUpdate` at `plugin.ts:69-72` has no callers); no interval, focus/visibility listener, or Rust event re-triggers it. Rust side `start_updates`/`run_update_check` (`src-tauri/src/lib.rs:273-279`, `commands.rs:984-988,1147-1197`) also runs once at open and only feeds sidebar/rail dots via `ViewState.updates`; Settings "Check again" reruns only the snapshot fetch and never updates the banner's plugin `Update` handle (`settings_snapshot.rs:222`, `commands.rs:1139-1144`). Focus/visibility pattern to mirror: `src/notifications/focus.svelte.ts`. Tests pinning today's one-check behavior: `src/App.update.test.ts:42-83` (check called exactly once on open, quiet failure), `src/App.language.test.ts`, `src/update/plugin.ts` consumers; Rust `src-tauri/tests/settings.rs:351`.

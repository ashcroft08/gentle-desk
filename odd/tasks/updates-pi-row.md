# Updates pane: handle pi (updated by gentle-shell update)

Branch: `fix/usage-modal-cleanup` worktree (from `origin/main` 7c99e4d, 0.15.0). Desktop backend + web.

## Specs

- **S1 (verbatim):** "aqui debes manejar tambien pi que se actualiza con gentle-shell update" — screenshot of Settings › Updates (rows "This app 0.15.0" and "Gentle Shell 5.4.0", the "1 chat is open" gate notice with Close the chats, Last checked + Check again, "The extensions are up to date." + Update extensions / `gentle-shell update --extensions`).
  Settings › Updates lists a `pi` row between This app and Gentle Shell. `pi` is the npm package `@earendil-works/pi-coding-agent`: `gentle-shell update` updates pi (while `gentle-shell upgrade` updates gentle-pi itself). The pi row shows the installed version (the `pi <version>` line that `gentle-shell --version` already prints; `--version --json` reports it too) and the latest version from npm `@earendil-works/pi-coding-agent/latest`; when the installed pi is behind, the row offers its Update action (`gentle-shell update`), gated by the same open-chat rule as the other rows and its own skip; when pi is up to date it shows no button. The update dot counts pi waiting too. Row reason names the latest pi version on npm. Only the app, pi and gentle-shell rows appear (extensions stay in their own block).

## Tasks

- T1 — S1 — Add the pi row end to end: runtime version parse (pi from `gentle-shell --version`), contract `UpdatesView.pi` + regenerated bindings, backend probe (`PI_REGISTRY` npm registry latest + installed from the version probe), skip/learned-nothing handling, frontend row (order app, pi, shell; action `update` → `gentle-shell update`), copy EN/ES, update dot, tests — route: worker — commit:

## Log

- L1 (verbatim): "aqui debes manejar tambien pi que se actualiza con gentle-shell update" + screenshot of the Updates pane.
- L2 (explore mxsgw252-2-fbvh): 0.14.0 removed the old pi row (`RELEASE_NOTES-0.14.0.md`, `odd/tasks/gentle-shell-only.md` S2/T1); it measured latest pi from npm `@earendil-works/pi-coding-agent/latest` and installed pi from the `pi <v>` line of `gentle-shell --version` (`crates/runtime/src/updates.rs:114-139`); old order was app, pi, shell; old action Update = `gentle-shell update`. Today: `UpdatesView` has only desk+shell (`contract.rs:2209-2255`); probe `settings/updates.rs:67-109`; `SHELL_REGISTRY` npm gentle-pi latest; argv table `terminal.rs:50-76` (`Update` → `["update"]`, `UpgradeShell` → `["upgrade"]`, `UpdateExtensions` → `["update","--extensions"]`); frontend rows `updates.ts:113-120`, copy `updates-copy.ts`, gate `UpdatesPane.svelte:86`, dot `update/dot.ts:41-45`; installed gentle-pi 5.4.0 confirms `gentle-shell update` updates the selected Pi (`scripts/pi-update.mjs`, docs `readme-reference.md:421,557-558,610-620`) and `upgrade` updates gentle-pi.

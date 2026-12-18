# gentle-shell on the machine: global install, app uses it

Branch: `feat/gentle-shell-machine` (from `origin/main` 0.14.2). Replaces the 0.14.x private bundled runtime model (`odd/tasks/gentle-shell-only.md` S2).

## Specs

- **S1 (verbatim):** "a ver yo tenia instalado gentle shell y mi app usaba eso, eso queria que se haga al instalar la primera vez" and "lo deberia instalar primero en la maquina"
  The app uses the machine's global gentle-shell (npm global prefix `%APPDATA%\npm`, same one a terminal runs), not a private runtime inside the app folder. On first install/run, if gentle-shell is missing, it is installed into the machine's global npm prefix automatically, without asking. If the machine already has gentle-shell, the app uses it and installs nothing.
- **S2 (verbatim):** "lo mio era una interfaz grafica para usar eso, entonces lo que yo pensaba hacer es que quien instala gentle-shell desktop por detras se instale gentle-shell de la terminal e instala luego la app de escritorio para usar eso"
  Installing Gentle Shell Desktop leaves `gentle-shell` usable from a normal terminal (`gentle-shell.cmd` on the user PATH) and the desktop app uses that same installation.
- **S3 (verbatim):** "un usuario que no tiene nada instalado e instala mi app necesariamente debe instalar gentle-shell yo ya tengo instalado o apesar de eso se debe embeber siempre?"
  A clean machine with no Node/npm still gets gentle-shell installed: the installer keeps the portable Node runtime only as the tool that runs the global install (no private gentle-pi copy in the app folder), and the first run installs `gentle-pi` from npm into the global prefix.
- **S4 (verbatim, carried from gentle-shell-only):** "quiero eliminar lo de pi y dejar solo para gentle-shell y que al momento de instalar el programa se instale gentle-shell ya no pregunte eso de que si tiene pi o aparte"
  No "Mi pi / Separado" question; gentle-shell-only home; no permission screen.
- **S5 (derived from S1/S2, gentle-shell-only L4):** in-app updates (`gentle-shell upgrade` / `update`) keep working on a machine with no system Node: app-launched children of the global gentle-shell carry the bundled Node/npm dir on PATH and `npm_config_prefix` pointing at the global prefix.

## Tasks

- T1 — S1-S5 — Global install and resolution: prepare only Node (no private gentle-pi), bundle Node only, launcher resolves global first with bundled Node/npm env for updates, shell installer installs into the global npm prefix, puts `node.exe` beside the shims and adds the prefix to the user PATH, update tests/docs/release — route: inline + gentle-ai-worker — commit: 120e170 (runtime code+tests), eba0bdc (bundle/tools/tauri/docs)
- T2 — S1-S5 — Independent verify (Risk: item 5 installer/environment) — route: gentle-ai-verify (mxsc7a6z-5-0k65 + mxsch02p-6-okm3) — PASSED: S1-S5 met, 0 blockers; first pass found B1 (clean-checkout Tauri resource) and B2 (WM_SETTINGCHANGE after PATH write), both fixed and re-verified; unverified: real clean-machine npm install + terminal check, `npx tauri build --no-bundle` on clean checkout — commit: none (verification only)

## Log

- L1 (verbatim user correction): "como? la cosa es que gentle-shell se instala y se puede usar en la terminal y lo mio era una interfaz grafica para usar eso, entonces lo que yo pensaba hacer es que quien instala gentle-shell desktop por detras se instale gentle-shell de la terminal e instala luego la app de escritorio para usar eso"
- L2 (verbatim): "a ver yo tenia instalado gentle shell y mi app usaba eso, eso queria que se haga al instalar la primera vez"
- L3 (verbatim): "lo deberia instalar primero en la maquina"
- L4 (evidence, explore mxsauwh4-1-vhyh): 0.14.x bundled private runtime: `tools/runtime/prepare.mjs:197-228` installs gentle-pi into `runtime/shell/app`; `tauri.conf.json:40-42` ships `runtime/shell/`; `crates/backend/src/launcher.rs:275-284` prefers bundled runtime before GENTLE_SHELL_BIN/PATH/%APPDATA%\npm; `shell_install.rs:89-99` runs `--prefix runtime/app`; MissingShell already auto-dispatches InstallShell (`MissingShell.svelte:56-58`); npm shims (`launcher.rs:319-341`) run `%dp0%\node.exe` when present else `node`; nothing sets user PATH today (no NSIS hook); release.yml runs prepare before `npx tauri build`; tests: `tests/bundled_runtime.rs`, `launcher/tests.rs`, `tests/shell_install.rs`, `tests/shell_install_command.rs`, `tools/runtime/prepare.test.mjs`.
- L5 (scope): branch `feat/gentle-shell-machine` created from origin/main (7d32fa9); local `main` is 3 old commits behind; runtime/cache untracked remain gitignored.
- L6 (evidence, T1 checks): gentle-backend launcher lib 23 (24 after the verifier's dedup boundary test), gentle-core i18n_messages 22, gentle-desk-app lib shell_install 3, settings::usage 14, settings::general 16, bundled_runtime 3, shell_install 12, shell_install_command 1, update_run 8; node tools/runtime/prepare.test.mjs 7 (8 after the placeholder test); cargo fmt --check OK; clippy clean (gentle-backend, gentle-core, gentle-desk-app --all-targets -D warnings); git check-ignore: node/.keep tracked-able, node/* ignored.
- L7 (slice boundary): commit 120e170 holds the runtime behavior + tests (launcher, shell_install, settings consumers, i18n, bundled_runtime tests); the bundle/tools/tauri/docs slice follows in its own commit on the same branch. Delivery (push, PR) is the maintainer's decision.
- L8 (unverified, needs a real Windows machine / CI): actual first-run `npm install -g gentle-pi` via bundled Node with network, real `reg add` + WM_SETTINGCHANGE seen by a fresh terminal, and `npx tauri build --no-bundle` / tauri-build resource validation on a clean checkout.

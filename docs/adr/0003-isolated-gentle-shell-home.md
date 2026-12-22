---
title: ADR 0003 — Isolate gentle-desk to the gentle-shell home
owner: gentle-desk
sources:
  - README.md
  - crates/backend/src/home.rs
  - crates/backend/src/launcher.rs
  - apps/desktop/src-tauri/src/shell_install.rs
  - apps/desktop/src-tauri/src/settings/paths.rs
  - odd/tasks/gentle-shell-only.md
  - odd/tasks/gentle-shell-machine.md
verified: 9321058
status: current
---

# ADR 0003 — Isolate gentle-desk to the gentle-shell home

## Status

Accepted.

## Context

- gentle-shell is installed globally on the machine (`npm install -g gentle-pi`, npm global prefix `%APPDATA%\npm` on Windows) and shares that installation with the terminal (`README.md` "First start"; `odd/tasks/gentle-shell-machine.md` S1-S2).
- The desk still needs a deterministic home for its children's sessions, auth store and config files. `crates/backend/src/home.rs` documents the rule: the desk always runs `gentle-shell` on `~/.gentle-shell/agent`, or `GENTLE_SHELL_HOME` when set, and passes `--isolated` (or `--home <dir>`) to every chat child and shell action.
- Earlier builds asked the user to choose between a "Mi pi" home and a separate one; `odd/tasks/gentle-shell-only.md` S2 and L1 record the decision to remove that question and keep gentle-shell only. Any `~/.pi/agent` folder on the machine is left untouched (`README.md`).
- Config files read by Settings come from the same rule: `profiles.json`, `profile-fallbacks.json` and `notifications.json` live in gentle-pi's config home (`<pi home>/gentle-ai` unless overridden), and `auth.json` lives in the agent directory (`apps/desktop/src-tauri/src/settings/paths.rs`).

## Decision

Every `gentle-shell` process launched by the desk (chat children and "Open in terminal" actions) runs on the isolated gentle-shell home:

- home flags are added by `home::with_home_flag`: `--home` from `GENTLE_SHELL_HOME` when set, otherwise `--isolated`;
- `home::agent_dir` resolves that to `<user home>/.gentle-shell/agent` (or the override); sessions live under `<agent dir>/sessions`;
- the app resolves the machine's global `gentle-shell` launcher (`GENTLE_SHELL_BIN`, then `PATH`, then `%APPDATA%\npm`) and reserves the bundled portable Node runtime for Node/npm environment and first-run install/repair only (`crates/backend/src/launcher.rs`; `apps/desktop/src-tauri/src/shell_install.rs`).

## Alternatives considered

- **"Mi pi" home choice or reusing `~/.pi/agent`**: removed by `odd/tasks/gentle-shell-only.md` S2; the desk no longer asks about pi and never modifies a `~/.pi/agent` folder.
- **Private bundled gentle-pi copy inside the app folder**: the 0.14.x model; replaced by `odd/tasks/gentle-shell-machine.md` S1-S3 so the app and the terminal share one global `gentle-shell` installation and a missing shell is installed into the machine's global npm prefix automatically.
- **Embedding Node in the app for everything**: rejected as the shell itself must be usable from a normal terminal; only Node/npm travels beside the app as the installer/updater tool (`tools/runtime/prepare.mjs`; `crates/backend/src/launcher.rs`).

## Consequences

- Sessions shown in the desk are the ones under `~/.gentle-shell/agent/sessions`; the terminal shares them because it uses the same home when invoked by the desk's actions.
- First start requires `gentle-shell` to be resolvable; otherwise the repair screen runs `npm install -g gentle-pi` automatically (`apps/desktop/src-tauri/src/shell_install.rs`).
- `GENTLE_SHELL_HOME`, `GENTLE_PI_CONFIG_HOME` and `GENTLE_SHELL_CONFIG_HOME` alter which store the desk reads; see [config.md](../operations/config.md).
- The isolated home is a plain directory on disk under the user's profile; its protection depends on the OS user profile permissions (see [data-classification.md](../security/data-classification.md)).

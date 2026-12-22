---
title: Settings
owner: gentle-desk
sources:
  - apps/desktop/src/settings/**
  - crates/runtime/src/app_config/**
  - apps/desktop/src-tauri/src/settings_commands.rs
  - apps/desktop/src-tauri/src/settings_snapshot.rs
  - apps/desktop/src-tauri/src/settings.rs
  - apps/desktop/src-tauri/src/settings/**
  - apps/desktop/src-tauri/src/bridge/settings.rs
verified: 59ae786
status: current
---

# Settings

The Settings dialog is a left rail of twelve sections and a right pane for the
selected section: General, Appearance, Terminal, Files, Updates, Packages,
Account, Language, Notifications, Phone, Data & backup, About
(`settings/sections.ts`). It edits the app's own config document
(`<roaming app data>/gentle-desk/config.json`) and reads machine facts once per
open (shell/account/update/environment checks). Profiles are deliberately not a
Settings section: they live in each chat's Profile tab.

## Who uses it

The desktop user changing preferences, inspecting the machine's tools/accounts
and updates, copying the phone setup instructions, and exporting/importing safe
preferences. The phone PWA exposes a closed subset of the same safe preferences
through its own routes (see [../phone/README.md](../phone/README.md)).

## Components

See [components.d2](components.d2).

| Component | Source | Role |
| --- | --- | --- |
| Dialog shell | `settings/SettingsDialog.svelte`, `SettingsRail.svelte`, `SettingsPane.svelte`, `sections.ts`, `search.ts`, `control-index.ts`, `focus-control.ts` | Rail as a vertical tablist (arrows/Home/End), section and control search, one snapshot read per open, keyed pane swap. |
| Panes | `settings/GeneralPane.svelte`, `ThemeCards.svelte`, `FontCards.svelte`, `TerminalPane.svelte`, `FilesPane.svelte`, `UpdatesPane.svelte`, `UpdateRows.svelte`, `UpdateRunBlock.svelte`, `PackagesPane.svelte`, `AccountPane.svelte`, `LanguagePane.svelte`, `NotificationsPane.svelte`, `NotificationSoundsCard.svelte`, `PhonePane.svelte`, `PhonePushCard.svelte`, `DataPane.svelte`, `AboutPane.svelte` | Draw and edit each section from the snapshot and live pushes. |
| Pane rules | `settings/appearance.ts`, `prefs.ts`, `updates.ts`, `usage.ts`, `phone-slice.ts`, `snapshot.svelte.ts`, `data-bridge.ts` | Pure range/preset guards, update row derivation, snapshot read lifecycle, export/import calls. |
| App config | `crates/runtime/src/app_config/**` | `AppConfig` document, lenient readers, clamping, atomic `load`/`save`, set-aside of unusable files, workspace folder status, window placement, panel widths. |
| Settings commands | `apps/desktop/src-tauri/src/settings_commands.rs` | `open_config_folder`, `export_settings`, `import_settings` with strict schema-1 validation. |
| Machine reads | `apps/desktop/src-tauri/src/settings.rs`, `settings_snapshot.rs`, `settings/{auth,general,paths,updates,usage,web,watch}.rs` | One snapshot load off the window thread: auth names/status, updates rows, environment tools, usage, config folder; directory watcher for `profiles.json`/`auth.json` changes. |

## External dependencies and contracts

- **Tauri IPC** — `dispatch_intent` (`SetTheme`, `SetFont`, `SetLanguage`,
  `SetNotifications`, `SetTerminalPrefs`, `ResetTerminalPrefs`,
  `SetEditorPrefs`, `ResetEditorPrefs`, `SetPanelWidths`, update/package
  actions), `settings_snapshot`, `usage_snapshot`, `open_config_folder`,
  `export_settings`, `import_settings`, `open_terminal`, notification sound
  commands. See [../../api/ipc-contract.md](../../api/ipc-contract.md).
- **Machine tools** — `gentle-shell` launcher, `node`, `git` version probes;
  `gentle-shell auth check`; npm registry and release manifest GETs (bounded
  8 s); pi auth/config files read-only. Nothing here writes pi's files.
- Containers: [../architecture/c4-containers.md](../../architecture/c4-containers.md).

## Documents in this folder

- [data.md](data.md) — `AppConfig` fields/types/defaults/ranges, export schema, snapshot.
- [states.md](states.md) — config load/save outcomes, snapshot read state, update card states.
- [flows.md](flows.md) — preference change, settings open/snapshot read, export/import.

## Open questions

- None.

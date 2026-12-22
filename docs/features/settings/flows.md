---
title: Settings — flows
owner: gentle-desk
sources:
  - apps/desktop/src/settings/SettingsDialog.svelte
  - apps/desktop/src/settings/snapshot.svelte.ts
  - apps/desktop/src-tauri/src/settings_snapshot.rs
  - apps/desktop/src-tauri/src/settings_commands.rs
  - crates/runtime/src/app_config/store.rs
  - apps/desktop/src-tauri/src/bridge/settings.rs
verified: 8d84ae7
status: current
---

# Settings — flows

## Change a preference

A control in a pane dispatches the matching `UiIntent` (for example `SetTheme`,
`SetFont`, `SetTerminalPrefs`); the bridge clamps/validates, compares with the
current value, saves the config atomically if it changed and pushes the new
`ViewState` slice. See [flow-preference-change.d2](flow-preference-change.d2).

Failure paths: the same value saves nothing; an out-of-range numeric value is
clamped by the config (the phone instead refuses it as 400); a save failure keeps
the previous file and surfaces in `config_notice`.

## Open Settings (snapshot read)

Opening the dialog calls `settings_snapshot` once off the window thread; the
gather runs the bounded machine reads in parallel/sequence and answers one plain
object. Each section draws its own status; "Check again" repeats the same load.
See [flow-settings-snapshot.d2](flow-settings-snapshot.d2).

Failure paths: a missing shell/node/git, an unreadable auth store or a registry
timeout leaves that section saying why and the rest of the snapshot whole.

## Export and import safe preferences

Export builds the schema-1 document from the in-memory config. Import parses and
validates the whole JSON strictly before touching config; only safe preferences
are applied in one edit and persisted through the same writer. See
[flow-export-import.d2](flow-export-import.d2).

Failure paths: wrong kind/schema, unknown fields, duplicate keys, wrong types,
bad enum values, out-of-range numbers refuse with a reason and leave the config
untouched.

## Open questions

- None.

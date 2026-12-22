---
title: Settings — states
owner: gentle-desk
sources:
  - crates/runtime/src/app_config/store.rs
  - crates/runtime/src/app_config/config.rs
  - apps/desktop/src-tauri/src/settings_commands.rs
  - apps/desktop/src/settings/snapshot.svelte.ts
  - apps/desktop/src/settings/updates.ts
  - apps/desktop/src/settings/data-bridge.ts
verified: 4e51960
status: current
---

# Settings — states

## Config load (`store.rs::load`)

| Outcome | Meaning | Result |
| --- | --- | --- |
| File missing | First run | Empty config, no notice |
| File valid | Document parses as version 1 | Loaded config, no notice |
| File unreadable | File exists but cannot be read | Empty config + `ConfigNotice{Damaged, aside: None}` |
| Damaged JSON/shape | `document::parse` rejects | Empty config + `ConfigNotice{Damaged}`; file moved aside to `config.json.corrupt-<unix seconds>` (never overwriting an earlier aside) |
| Unknown version | Version other than 1 | Empty config + `ConfigNotice{UnknownVersion{found}}`; file moved aside |

The notice's message is always English (the config that would name the user's
language is the unreadable one) and reaches Settings as `config_notice`.

## Config save

`save` writes `config.json.tmp` in the same folder and renames it over the target,
so a reader never sees a half-written file; on failure the previous file stays
and the temp file is removed. A preference setter returns whether anything
changed: setting the same value saves nothing and moves no revision.

## Preference change

Preference edits go through `UiIntent` and one config edit
(`bridge/settings.rs`, `bridge/prefs.rs`): clamp/validate, compare, save atomically,
re-emit `ViewState` so the live slice (theme, font, language, terminal/editor
prefs, panel widths) updates without restart. Import is the strict exception: a
bad document refuses before any config mutation
(`settings_commands.rs::parse_import`).

## Snapshot read (`settings/snapshot.svelte.ts`)

The dialog asks once when it opens and draws live pushed slices until the answer
lands; "Check again" asks the same load again (coalesced while busy). A section
whose read failed shows its own status, never a guessed default.

## Update card states (`settings/updates.ts`)

- `checked = false` until the first check answers: no empty "up to date" card.
- Each row is `behind` / current / unknown (`known = false` when a registry or
  version read did not answer); unknown is never "up to date".
- Card flags: `available`, `upToDate` (all rows read and none behind),
  `partial` (a row unread), `checking`.
- Skip state: at most one stored `skipped_update` version, applied to the row
  whose `latest` is the greatest version; the row offers Skip or the way back.

## Export / import (`data-bridge.ts`, `settings_commands.rs`)

`open_config_folder` creates the folder when missing and opens it; no config path
resolves → refusal. `export_settings` builds the schema-1 document.
`import_settings` answers the updated `ViewState` on success or a reason on
refusal; the config is untouched on every refusal.

## Open questions

- None.

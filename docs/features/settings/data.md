---
title: Settings — data
owner: gentle-desk
sources:
  - crates/runtime/src/app_config/**
  - apps/desktop/src-tauri/src/settings_commands.rs
  - apps/desktop/src-tauri/src/settings_snapshot.rs
verified: 13538b0
status: current
---

# Settings — data

Source of truth: `crates/runtime/src/app_config/config.rs` and its submodules,
`apps/desktop/src-tauri/src/settings_commands.rs`,
`apps/desktop/src-tauri/src/settings_snapshot.rs`.

## Entity diagram

See [settings-data.d2](settings-data.d2).

## Config document (`AppConfig`, `CONFIG_VERSION` = 1)

Path: `<roaming app data>/gentle-desk/config.json` (`app_config/paths.rs`).
Every field except `version` and `workspaces` is additive and read leniently: an
absent or unknown value reads as its default instead of damaging the document.
Fields equal to their default are not written (so untouched files stay as older
builds wrote them).

| Field | Type | Default | Valid values / range | Meaning |
| --- | --- | --- | --- | --- |
| `version` | u32 | 1 | only 1 is read; another version is set aside | Document version |
| `theme` | `Theme` | `system` | `system`, `dark`, `Gentle`, `Gentleman-Cute`, `Gentleman-Sexy`, `light` | Window appearance |
| `font` | `Font` | `system` | `system`, `arial`, `verdana`, `georgia` | Window font family |
| `font_size` | `FontSize` | `100` | `90`, `100`, `110`, `125` (%) | Base text size step |
| `language` | `Option<Language>` | none | `en`, `es` (case/space-insensitive parse) | App's own words; absent = web side follows system locale |
| `notifications` | `Notifications` | `when-unfocused` | `when-unfocused`, `off` | Tone/toast when window is not in front |
| `phone_access` | bool | `false` | true/false; written only while true | Loopback phone server switch |
| `phone_push` | bool | `false` | true/false; written only while true | Web Push routes/store switch |
| `window` | `Option<WindowState>` | none | `x,y i32; width,height u32; maximized,fullscreen,minimized bool` | Last window rectangle and flags |
| `panel_widths` | `PanelWidths` | sidebar 280, status 320, thread 360, terminal 480 px | sidebar 220–420, status 280–420, thread 260–900, terminal 280–900 | Resizable panel widths (logical px) |
| `terminal` | `TerminalPrefs` | see [../terminal/data.md](../terminal/data.md) | shell enum, font 10–24, scrollback 100–10000, cursor, right click | Terminal preferences |
| `editor` | `EditorPrefs` | `preview`, 13 px, tab 2, wrap false, 200 KB | markdown_view `preview\|split\|edit`, font 10–24, tab `2\|4\|8`, highlight 32–1024 KB | Files / editor preferences |
| `last_run_version` | `Option<String>` | none | version text | Version of the last run (what's-new dismissal) |
| `skipped_update` | `Option<String>` | none | strict `x.y.z` only | Update version the user skipped |
| `workspaces` | `WorkspaceEntry[]` | empty | `{path: string, collapsed: bool}` | Added folders in add order; canonical path |

`PanelWidths` and `TerminalPrefs`/`EditorPrefs` clamp stored numbers per member;
`EditorPrefs.tab_size` snaps to an allowed size. `folder_key` compares two
spellings of one folder so the same folder added twice is one workspace.

## Export document (`SettingsFile`)

Kind `gentle-desk-settings`, schema `1`, pretty JSON, `deny_unknown_fields`:
`kind`, `schema`, `theme`, `font`, `font_size`, `language`,
`notifications`, `terminal`, `editor` only. Credentials, provider accounts,
phone secret/push flags, workspaces, window state and panel widths never travel.

Import validates strictly before touching config: no duplicate JSON keys
(`UniqueKeys`), exact kind and schema, field shapes, allowed enum values and
ranges (`validate_terminal`, `validate_editor`); a refusal leaves the config
untouched. Applying writes only the safe preferences in one edit.

## Settings snapshot (`SettingsSnapshot`, `settings_snapshot.rs`)

One read per dialog open, gathered off the window thread:
`theme`, `font`, `font_size`, `language`, `notifications`,
`terminal_prefs`, `editor_prefs`, `config_folder?`, `shell{…}`,
`app_version?`, `open_chats`, `config_notice?`, `auth{providers[]}`,
`updates{…}`, `general{tools[], read_at?}`. Each read keeps its own status; a
failing source says so in its section and leaves the rest of the snapshot whole.

## Usage and phone slices

- `usage_snapshot(force)` returns cached/fresh subscription usage from the shell's
  usage sources; `UsagePane.svelte` / `usage.ts` draw it.
- `PhoneView` is documented in [../phone/data.md](../phone/data.md).

## Open questions

- None.

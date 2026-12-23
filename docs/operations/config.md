---
title: Configuration surface
owner: gentle-desk
sources:
  - crates/runtime/src/app_config/**
  - crates/runtime/src/cache_path.rs
  - crates/runtime/src/profiles.rs
  - apps/desktop/src-tauri/src/config.rs
  - crates/backend/src/dirs.rs
  - crates/backend/src/home.rs
  - crates/backend/src/launcher.rs
  - apps/desktop/src-tauri/src/settings/paths.rs
  - apps/desktop/src-tauri/tauri.conf.json
  - Cargo.toml
verified: df6923d
status: current
---

# Configuration surface

## Files and roots

| What | Path | Grounding |
| --- | --- | --- |
| App config | `<roaming app data>/gentle-desk/config.json` (`%APPDATA%\gentle-desk\config.json`; on Linux `$XDG_CONFIG_HOME/gentle-desk/config.json` else `~/.config/gentle-desk/config.json`) | `crates/runtime/src/app_config/paths.rs`; `apps/desktop/src-tauri/src/config.rs`; `crates/backend/src/dirs.rs` |
| Corrupt config aside | `<roaming app data>/gentle-desk/config.json.corrupt-<unix seconds>` | `crates/runtime/src/app_config/store.rs` |
| Session index cache | `<local app data>/gentle-desk/session-index.json` (`%LOCALAPPDATA%\gentle-desk\session-index.json`; on Linux `$XDG_CACHE_HOME/gentle-desk/session-index.json` else `~/.cache/gentle-desk/session-index.json`) | `crates/runtime/src/cache_path.rs`; `crates/backend/src/dirs.rs`; `crates/backend/src/session_cache.rs` |
| Bundled D2 skill | `<local data>/gentle-desk/skills/d2-diagrams/SKILL.md` (`%LOCALAPPDATA%` on Windows; on Linux `$XDG_DATA_HOME` else `~/.local/share`) | `apps/desktop/src-tauri/src/skills.rs`; `crates/backend/src/dirs.rs` |
| Phone state folder | `<roaming app data>/gentle-desk/phone/` (`%APPDATA%` on Windows; on Linux `$XDG_DATA_HOME/gentle-desk/phone/` else `~/.local/share/gentle-desk/phone/`) | `apps/desktop/src-tauri/src/phone/prefix.rs` (`state_dir`); `apps/desktop/src-tauri/src/phone/service.rs`; `crates/backend/src/dirs.rs` |
| Phone secret prefix | `<roaming app data>/gentle-desk/phone/prefix` (64 hex) | `apps/desktop/src-tauri/src/phone/prefix.rs` |
| Web Push key + subscriptions | `<roaming app data>/gentle-desk/phone/vapid-key`, `push-subscriptions.json` | `apps/desktop/src-tauri/src/phone/push/mod.rs` |
| Phone-uploaded documents | `<roaming app data>/gentle-desk/phone/attachments/<uuid>.<ext>` | `apps/desktop/src-tauri/src/phone/attachments.rs` |
| Synthesized notification tones | `<cache root>/gentle-desk/sounds/<id>.wav` (`%LOCALAPPDATA%` on Windows; on Linux `$XDG_CACHE_HOME` else `~/.cache`; system temp folder when no cache root exists) | `apps/desktop/src-tauri/src/notification_sound.rs`; `crates/backend/src/dirs.rs` |
| gentle-shell agent directory | `~/.gentle-shell/agent` by default; `GENTLE_SHELL_HOME` sets `--home`; `--home` in app args also honoured | `crates/backend/src/home.rs` |
| Pi sessions | `<agent dir>/sessions/--<encoded-cwd>--/*.jsonl` | `crates/backend/src/session_index.rs`; `apps/desktop/src-tauri/src/settings/paths.rs` |
| Provider auth store | `<agent dir>/auth.json` | `apps/desktop/src-tauri/src/settings/paths.rs` |
| gentle-pi config home | `<pi home>/gentle-ai` by default (`~/.gentle-shell/gentle-ai`); precedence: bundled prefix (unset in the desk), `GENTLE_PI_CONFIG_HOME`, absolute `GENTLE_SHELL_CONFIG_HOME`, then `<pi home>/gentle-ai` | `crates/runtime/src/profiles.rs`; `apps/desktop/src-tauri/src/settings/paths.rs` |
| Profiles / fallbacks / notifications | `<config home>/profiles.json`, `profile-fallbacks.json`, `notifications.json` | `apps/desktop/src-tauri/src/settings/paths.rs`; `crates/runtime/src/profiles.rs`; `crates/runtime/src/notifications.rs` |
| Shell's settings | `<agent dir>/settings.json` (read for the `pi-usage-sources` package entry) | `crates/runtime/src/usage.rs` |
| Workspace root (Cargo) | Workspace members `crates/gentle-core`, `crates/backend`, `crates/term`, `crates/app`, `crates/runtime`, `apps/desktop/src-tauri`; `spikes` excluded; dev profile line-tables-only; `debugging` profile inherits dev with full debug info. | `Cargo.toml` |
| Tauri app config | Product name, identifier `dev.gentle.desk`, version, window min size 800×560, `frontendDist: ../dist`, NSIS per-user target, bundled resources `runtime/shell/node/`, updater public key and endpoint. | `apps/desktop/src-tauri/tauri.conf.json` |

## App config document (`config.json`, version 1)

`CONFIG_VERSION = 1`; any other version is not migrated — the file is set aside (`config.json.corrupt-<unix>`), an empty config is used, and a notice explains what happened (`crates/runtime/src/app_config/config.rs`; `store.rs`).

| Field | Shape / default | Notes |
| --- | --- | --- |
| `version` | `1` | Written as `CONFIG_VERSION`. |
| `theme` | `system` by default; closed set `system`, `dark`, `light`, `Gentle`, `Gentleman-Cute`, `Gentleman-Sexy` | Lenient: unknown reads as `system`. |
| `font` | `system`; closed set `system`, `arial`, `verdana`, `georgia` | Lenient read. |
| `font_size` | 90% / 100% (default) / 110% / 125% | Lenient read. |
| `language` | `null` (default) or `en` / `es` | Absent/unknown reads as `None`; stored preference wins over system locale. |
| `notifications` | `when-unfocused` (default) or `off` | Written only when not the default. |
| `phone_access` | `false` default | Written only while on; additive, non-bool reads as off. |
| `phone_push` | `false` default | Written only while on; additive, non-bool reads as off. |
| `window` | `null` until known; position/size/maximized/fullscreen/minimized | Lenient read. |
| `panel_widths` | sidebar/status/thread widths with clamps | Lenient per-member clamping (`layout::or_default`). |
| `terminal` | shell (`auto`/`pwsh`/`windows-powershell`/`cmd`/`git-bash`), font size 10–24 (default 13), scrollback 100–10000 (default 1000), cursor blink, cursor style, right click | Additive, per-member clamped (`crates/runtime/src/app_config/terminal.rs`). |
| `editor` | markdown view, font size 10–24 (default 13), tab size 2/4/8 (default 2), word wrap, highlight limit 32–1024 KB (default 200) | Additive, per-member clamped (`crates/runtime/src/app_config/editor.rs`). |
| `last_run_version` | `null` or a version string | Written when the what's-new modal is dismissed or at startup when notes cannot be shown. |
| `skipped_update` | `null` or strict `x.y.z` version | Unknown/incomparable reads as `None`. |
| `workspaces` | Ordered list of workspace entries (canonical folder path + collapsed state) | Grouped by `folder_key`; the same folder added twice is one workspace. |

- Missing config file = normal empty config, no notice. Missing settings root (no config path: `APPDATA` absent on Windows, or no `XDG_CONFIG_HOME`/`HOME` fallback on Linux) = in-memory empty config and `NO_PATH_NOTICE` shown once; nothing is persisted that run (`apps/desktop/src-tauri/src/config.rs`; `crates/backend/src/dirs.rs`).
- Saves are atomic (temp file in the same directory, then rename over the target) through one writer (`ConfigWriter`); a failed save leaves the change in memory only and reports it (`apps/desktop/src-tauri/src/config/writer.rs`).
- Safe settings export/import: kind `gentle-desk-settings`, schema `1`, carries only `theme`, `font`, `font_size`, `language`, `notifications`, `terminal`, `editor`; unknown keys, duplicate keys, wrong types/enums and out-of-range values are refused (`apps/desktop/src-tauri/src/settings_commands.rs`).

## Environment variables

| Variable | Effect | Grounding |
| --- | --- | --- |
| `APPDATA` | Legacy roaming app data root: `gentle-desk/config.json` and `gentle-desk/phone/`. When set and non-empty it wins on any OS; absent on Linux falls back to `$XDG_CONFIG_HOME` (config) or `$XDG_DATA_HOME` (phone state); absent on Windows stays `None`. | `crates/backend/src/dirs.rs`; `apps/desktop/src-tauri/src/config.rs`; `apps/desktop/src-tauri/src/phone/service.rs` |
| `LOCALAPPDATA` | Legacy local app data root: `gentle-desk/session-index.json`, bundled skills and notification sound cache; also used to locate the D2 install (`Programs\D2\d2.exe`) and terminal/D2 aliases (platform-specific, no XDG fallback). When set and non-empty it wins on any OS; absent on Linux falls back to `$XDG_CACHE_HOME` (cache files) or `$XDG_DATA_HOME` (skills); absent on Windows stays `None` (notification sounds fall back to the system temp folder). | `crates/backend/src/dirs.rs`; `apps/desktop/src-tauri/src/sessions/startup.rs`; `apps/desktop/src-tauri/src/skills.rs`; `apps/desktop/src-tauri/src/notification_sound.rs`; `apps/desktop/src-tauri/src/d2_commands.rs`; `apps/desktop/src-tauri/src/terminal.rs` |
| `XDG_CONFIG_HOME` | Non-Windows config root when `APPDATA` is unset/empty; `gentle-desk/config.json`. Empty/unset uses `$HOME/.config`. | `crates/backend/src/dirs.rs` |
| `XDG_CACHE_HOME` | Non-Windows cache root when `LOCALAPPDATA` is unset/empty; session index cache and notification tones. Empty/unset uses `$HOME/.cache`. | `crates/backend/src/dirs.rs` |
| `XDG_DATA_HOME` | Non-Windows data root when the legacy variable is unset/empty; bundled skills and phone state. Empty/unset uses `$HOME/.local/share`. | `crates/backend/src/dirs.rs` |
| `USERPROFILE` / `HOME` | User home used for the isolated home (`~/.gentle-shell/agent`), phone home-folder browsing, and the Linux XDG fallback base (`$HOME/.config`, `$HOME/.cache`, `$HOME/.local/share`). | `crates/backend/src/home.rs`; `crates/backend/src/dirs.rs`; `apps/desktop/src-tauri/src/phone/files.rs` |
| `PATH` | Launcher search after `GENTLE_SHELL_BIN` and before the npm global folder; also read for tool probes and terminal shell discovery. | `crates/backend/src/launcher.rs`; `apps/desktop/src-tauri/src/terminal_session.rs` |
| `GENTLE_SHELL_BIN` | Overrides launcher resolution: a JS entry, shim or directly executable file; wins over `PATH` and npm global folder; a non-existent path is a launcher error. | `crates/backend/src/launcher.rs` |
| `GENTLE_SHELL_HOME` | Developer override: children get `--home <dir>` instead of `--isolated`; also determines the agent dir and config home base. | `crates/backend/src/home.rs`; `crates/runtime/src/profiles.rs` |
| `GENTLE_DESK_BUNDLED_RUNTIME` | Overrides the bundled runtime root (`runtime/shell` beside the exe) for development/tests. | `crates/backend/src/launcher.rs` |
| `GENTLE_PI_CONFIG_HOME` | Names gentle-pi's config home directly (profiles/fallbacks/notifications). | `crates/runtime/src/profiles.rs`; `apps/desktop/src-tauri/src/settings/paths.rs` |
| `GENTLE_SHELL_CONFIG_HOME` | Launcher's config-home marker, honoured only when absolute. | `crates/runtime/src/profiles.rs`; `apps/desktop/src-tauri/src/settings/paths.rs` |
| `GENTLE_DESK_REGEN_BINDINGS=1` | Test flag: rewrite the window's `bindings.ts` from the contract drift test. | `apps/desktop/src-tauri/tests/contract_bindings.rs` |
| `GENTLE_DESK_REGEN_PHONE_CONTRACT=1` | Test flag: rewrite the phone `contract.ts` from its drift test. | `apps/desktop/src-tauri/tests/phone_contract_bindings.rs` |
| `GENTLE_DESK_NPM` | Test seam: npm program used by the shell installer instead of the bundled/host npm. | `apps/desktop/src-tauri/src/shell_install.rs` |
| `GENTLE_SHELL_INTERACTIVE_HOST=1` | Set by the desk on chat children to activate the child's `gentle-desktop-rpc` channel; not a user setting. | `crates/backend/src/chat_host/spawner.rs`; `crates/gentle-core/src/rpc/desktop.rs` |
| `GENTLE_PI_ORCHESTRATOR_MODE` | Set by the spawner on a child when the session has a chosen orchestrator mode; internal child environment. | `crates/backend/src/chat_host/spawner.rs` |
| `npm_config_prefix` | Set on children of the bundled runtime to the machine's global npm prefix so `gentle-shell upgrade`/`update` hit the global install. | `crates/backend/src/launcher.rs` |

## Runtime validation rules worth knowing

- Phone settings changes are strict on the phone: out-of-range terminal/editor values answer 400 instead of being clamped; desktop UI/config reads clamp additive fields leniently (`docs/phone-access.md` "Change"; `crates/runtime/src/app_config/terminal.rs`; `editor.rs`).
- `phone_access` and `phone_push` are written to `config.json` only while on; turning them off removes the key from the saved document (`crates/runtime/src/app_config/config.rs`).
- App config notice text is always English because the file that would have named the user's language could not be read (`crates/runtime/src/app_config/store.rs`).

## Open questions

- Should profile files (`profiles.json`, `notifications.json`) be editable directly in the desk? TBD (owner: maintainer); today profile edits go through the chat child and notifications policy commands, while most other profile editing stays in gentle-shell.
- Should the app config version introduce migrations in the future? TBD (owner: maintainer); currently unknown versions are set aside with an empty config (`crates/runtime/src/app_config/config.rs`).

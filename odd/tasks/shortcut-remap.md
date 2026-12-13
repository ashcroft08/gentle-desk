# Remappable keyboard shortcuts

STATUS: SHELVED 2026-12-13 (L4). Not scheduled; revisit when the app has a real
command surface (status panel, new chat, search, chat switching) or a first real
key conflict is reported. The plan below is the starting document then.

The maintainer ruled (L1): not the cheap version - the optimal and complete
one, well planned: a Settings section that LISTS the app's shortcuts and lets
each one be REMAPPED (capture the combo, detect conflicts, persist per user).
Inventory (explore, 2026-12-13): handlers are scattered per component today
(composer/keys.ts is the only shared predicate); persistence home is the
app-level `config.json` (`crates/runtime/src/app_config/`, additive fields,
CONFIG_VERSION 1), the same class of preference as theme/font/language.

Scope rule from the inventory: remappable = COMMANDS the user issues; widget
NAVIGATION (rails, pickers, rename inputs, menu arrows) is fixed platform
behaviour and is drawn read-only. Escape stays the close/cancel key of dialogs
(bits-ui owns it); remapping Escape-to-stop is allowed only for the composer's
stop command, not for closing dialogs.

## Specs

- S1: a new Settings section (rail + search integrated) titled Atajos/Shortcuts
  with one row per shortcut: action name, the current combo as a pill, and an
  Edit action.
- S2: capture: clicking Edit enters a capture state ("Press the new
  combination…"), the next keydown with a modifier is the new combo, Escape
  cancels the capture (it never closes the dialog while capturing), clicking
  elsewhere cancels too.
- S3: conflicts: assigning a combo that another command already uses asks
  inline (warning naming the other action) and requires an explicit confirm
  before both switch (the other action falls back to its default); assigning a
  combo a fixed navigation behaviour uses is refused with the reason line.
- S4: persistence: the resolved keymap lives in app-level `config.json` under a
  `shortcuts` object written ONLY when a value is non-default (DocumentRef
  skip_serializing_if pattern); unknown keys fall back to defaults on read
  (additive rule); survives app updates; per-user, not per-profile.
- S5: every row offers restore-to-default; a footer action restores ALL rows.
- S6: every listed word has EN and ES parity; the pane is reachable from the
  rail and from search (keywords).
- S7: consumers read the resolved keymap instead of hardcoded keys: composer
  send/newline (migrating composer/keys.ts), composer stop, jump-to-latest,
  and the status-panel toggle (when odd/tasks/status-panel.md ships). Widget
  navigation handlers are NOT touched.
- S8: nothing else changes - no global (OS-level) shortcuts, no per-profile
  shortcuts, no new dependency.

## Tasks

- T1 (S2-S3) Route: gentle-ai-worker: `apps/desktop/src/shortcuts/keys.ts` +
  `shortcuts.svelte.ts` (combo parse/format/match, resolved keymap store,
  conflict resolution) with tests; the capture state machine.
- T2 (S4) Route: gentle-ai-worker: persistence - `UiIntent::SetShortcuts`
  (contract.rs + intent.rs + bindings regen), `bridge/shortcuts.rs`,
  `app_config/config.rs` + `store/document.rs` (additive field), fixture test
  proving defaults survive a config from an older version.
- T3 (S1-S2-S3-S5-S6) Route: gentle-ai-worker: the ShortcutsPane + copy + rail
  registration + SettingsDialog wiring + parity tests (design/<slug> artboard
  approved before this starts).
- T4 (S7) Route: gentle-ai-worker: consumers read the keymap (composer,
  JumpLatest, status-panel toggle), hint text from copy.ts, PRESERVE battery.

## Allowed edit surfaces

- apps/desktop/src/shortcuts (new)
- apps/desktop/src/settings
- apps/desktop/src/composer
- apps/desktop/src/chat
- apps/desktop/src/thread
- apps/desktop/src-tauri/src/contract.rs, intent.rs, bridge.rs, lib.rs,
  bridge/shortcuts.rs (new)
- apps/desktop/src/contract/bindings.ts
- apps/desktop/src/test-support
- crates/runtime/src/app_config

## Log

- L1 (2026-12-13, verbatim): «a ver no quiero la mas barata y ni la mas
  rapida, quiero la mas optima y completa, con una buena planificacion claro»
  - answering how to approach shortcuts in Settings.
- L2 (2026-12-13, maintainer): the panel's keyboard hint is dropped from its
  footer because «quiero ver si creamos en configuracion para lo que son los
  atajos para poder hacer cosas en la app para las personas que desean».
- L3 (2026-12-13, explore): full inventory recorded in this document's plan
  source; scattered handlers; config.json is the persistence fit; 10 files
  named.
- L4 (2026-12-13): SHELVED. The maintainer asked for a real opinion: today's keys are universal conventions
  (Enter/Shift+Enter/Escape) nobody needs to remap; the full remap would be the costliest part for the least value,
  and remapping Escape risks colliding with the dialog primitive. Maintainer chose to shelve with the plan kept.
  design/shortcut-remap/01-shortcuts.html stays as the unapproved reference.

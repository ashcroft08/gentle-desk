# notification-sounds: shared Gentle Shell sounds and in-app configuration

gentle-desk's alerts should play the notification sounds the user configured
in Gentle Shell (`<config home>/notifications.json`, the same file GPUI reads
and writes) and Settings › Notifications should let the user configure those
sounds (master switch, per-alert sound picker, per-alert test) from the app.

## Specs

- S1: "es posible hacer que suenen los sonidos de las notificaciones que se configuro y ademas que se configure aqui en la app, porque en gentle shell gpui si suenan pero aqui en la app solo tengo la basica de windows"

## Tasks

- T1 (worker): `gentle-runtime` notifications policy module (schema, validation, default preset, Policy, Change, atomic write, Alert mapping reply→agent.completed, needs-you→agent.attention, failure→agent.failed) and Tauri native sound module (bundled WAV tones success/error/attention + SoundPlayer/afplay/paplay playback, bounded, one at a time) with tests.
- T2: Tauri contract commands (`notification_sounds`, `set_notification_sounds_{enabled,event,tone}`, `test_notification_sound`, `play_notification_sound`), settings path for notifications.json, bindings regeneration and tests.
- T3: Frontend: tone.ts plays the configured sound natively per alert kind (instead of WebAudio), notify.ts passes the kind, Settings Notifications pane configures shared sounds (master switch, 3 alert rows with tone select + test, file state/warnings) with EN/ES copy and styles; update/add tests.
- T4: Verify (Rust fmt/clippy/tests, frontend check/lint/full suite/build, independent verify), commit, PR, merge and push.

## Log

- L1: "es posible hacer que suenen los sonidos de las notificaciones que se configuro y ademas que se configure aqui en la app, porque en gentle shell gpui si suenan pero aqui en la app solo tengo la basica de windows"
- L2 (evidence, 2026-12-20): T1 done by gentle-ai-worker: `crates/runtime/src/notifications.rs` (schema/validation/default preset, Alert mapping reply→agent.completed/needs-you→agent.attention/failure→agent.failed, Policy load/changed/apply atomic write, tests 7) and `apps/desktop/src-tauri/src/notification_sound.rs` (builtin WAV tones success/error/attention matching Gentle Shell sizes, cache resolution, one-at-a-time playback with 11s timeout, PowerShell SoundPlayer/afplay/paplay, tests 5). T2 done: settings::notifications_path (config home from SettingsPaths.notifications), contract types (NotificationAlert/NotificationBuiltInTone/NotificationToneView/NotificationPolicyState/NotificationSoundRow/NotificationSoundsView/NotificationTestOutcome/NotificationTestView), commands `notification_sounds`, `set_notification_sounds_{enabled,event,tone}`, `test_notification_sound`, `play_notification_sound` registered, bindings regenerated, notification_commands tests 3. T3 done: policy-bridge, tone.ts now asks native playback per AlertKind, notify.ts passes alert.kind, try.ts plays reply sound; NotificationsPane wraps existing card in `.npane` and adds NotificationSoundsCard (master switch, 3 alert rows with switch/select/Test, warnings, file/note; EN/ES sound-copy); copy lines updated to no longer claim a tone when sounds may be off; CSS in styles/settings.css. Focused: tone 3, sound-copy 1, NotificationSoundsCard 8, NotificationsPane/notifications-copy/SettingsDialog/App tests 114 passed; `npm run check` 0 errors, `npm run lint` clean; Rust fmt check, clippy -p gentle-runtime -p gentle-desk-app clean, gentle-runtime tests, app lib 269, contract_bindings pass.

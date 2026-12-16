# Phone PWA: chat opening never shows the loading screen, and thumbnails break after a remount

Two maintainer-reported defects after installing 0.12.2.

## Specs

- S1 (L1 verbatim): «el diseño de cargar un chat no está» - opening a chat (screenshot: header + tabs, "Este chat todavía no tiene nada que mostrar", enabled composer) must show the loading screen designed in `chat_cargando.html` (spinner «Cargando conversación...», skeleton, disabled composer) while the chat's rows are still on their way, not the empty-chat text.
- S2 (L2 verbatim): «lo previsualizar las imágenes se ven asi» (screenshot: the attachment tile shows a broken-image glyph instead of the thumbnail) - an image in the attachment strip must keep its preview across remounts/held drafts; today the object URL is revoked while the item still exists in the held draft (broken image).
- S3 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez (nice -n 19, -j 1, vitest --maxWorkers=2); nunca cargo test --workspace.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»

## Tasks

- T1 (S1) worker: loading rule while a chat's rows are pending (snapshot present but rows not yet delivered - find the real signal in the phone snapshot/state), skeleton screen shown instead of the empty text; loaded zero-row chat keeps the empty text. Commit: be900d9
- T2 (S2) worker: preview URL lifecycle fixed so held draft items keep a valid object URL across remounts (revoke only on remove/send/eviction). Commit: be900d9

## Log

- L1 (2026-12-16, maintainer, verbatim): «el diseño de cargar un chat no está»
- L2 (2026-12-16, maintainer, verbatim): «lo previsualizar las imágenes se ven asi» (broken-image icon in the tile; screenshot also shows the >8 MiB card and the tile kept across that screen)
- L3 (parent note): T3 (phone-chat-states) built the loading screen behind `chat === null`; on the real phone the first snapshot arrives with an empty row list, so the ChatScreen empty text is drawn instead. T7 (phone-draft-keep) keeps draft/attachments per chat id; the queue's dispose/release still revokes preview URLs on unmount while the held items keep their `previewUrl`, so the `<img>` renders broken after a remount.

# Phone PWA: chat opening never shows the loading screen, and thumbnails break after a remount

Two maintainer-reported defects after installing 0.12.2.

## Specs

- S1 (L1 verbatim): «el diseño de cargar un chat no está» - opening a chat (screenshot: header + tabs, "Este chat todavía no tiene nada que mostrar", enabled composer) must show the loading screen designed in `chat_cargando.html` (spinner «Cargando conversación...», skeleton, disabled composer) while the chat's rows are still on their way, not the empty-chat text.
- S2 (L2 verbatim): «lo previsualizar las imágenes se ven asi» (screenshot: the attachment tile shows a broken-image glyph instead of the thumbnail) - an image in the attachment strip must keep its preview across remounts/held drafts; today the object URL is revoked while the item still exists in the held draft (broken image).
- S4 (L4 verbatim): «La previsualización sigue sin valer por favor arregla bien» - the thumbnail is still broken after 0.12.3 (screenshot: a broken-image glyph in the tile). Root cause found: the phone shell's Content-Security-Policy (`apps/desktop/src-tauri/src/phone/response.rs` SHELL_POLICY) sets `img-src 'self'`, which blocks the `blob:` object URL of the preview. The policy must allow `blob:` for images (CSP test updated honestly; no other directive widened).
- S5 (L5 verbatim): «otra cosa elimina eso de ya estás abierto y eso que aparece por un rato al cargar la conversación se ve feo e inentedible que aparezca eso» - the «Ya estaba abierta» band (`copy.alreadyOpen`, shown when the resume/continue answers `already_open`) must not be shown while loading; remove that notice.
- S7 (L7 verbatim): «sigue pasando lo mismo de que tengo adjuntas imagenes y al responderme se eliminan» - a chat's draft (text, attachments and previews) must survive an ordinary streaming reply of the SAME chat, including the rekey `new-*` -> `session:*` a reply can trigger while the draft is held; cleared only by successful send, explicit removal or navigating away, never by a reply.
- S6 (L6, from the same screenshots): one chat still shows «Este chat todavía no tiene nada que mostrar» while its rows are on their way (the `Opening` mark heuristic is not enough: a chat without `Opening` - or whose mark changed before the history answer - falls back to the empty text). The loading state must follow a real "rows not loaded yet" fact from the phone projection (add the smallest honest field on the Rust side with tests), never a guess; a genuinely loaded zero-row chat keeps the empty text.
- S3 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez (nice -n 19, -j 1, vitest --maxWorkers=2); nunca cargo test --workspace.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»

## Tasks

- T1 (S1) worker: loading rule while a chat's rows are pending (snapshot present but rows not yet delivered - find the real signal in the phone snapshot/state), skeleton screen shown instead of the empty text; loaded zero-row chat keeps the empty text. Commit: be900d9
- T3 (S4) worker: allow `blob:` in the shell CSP img-src so the thumbnail renders; test updated. Commit: -
- T4 (S5) worker: remove the «Ya estaba abierta» notice while resuming/loading. Commit: -
- T5 (S6) worker: honest rows-loaded signal in the phone projection so every opening chat shows the loading screen until its rows arrive. Commit: -
- T2 (S2) worker: preview URL lifecycle fixed so held draft items keep a valid object URL across remounts (revoke only on remove/send/eviction). Commit: be900d9

## Log

- L1 (2026-12-16, maintainer, verbatim): «el diseño de cargar un chat no está»
- L2 (2026-12-16, maintainer, verbatim): «lo previsualizar las imágenes se ven asi» (broken-image icon in the tile; screenshot also shows the >8 MiB card and the tile kept across that screen)
- L3 (parent note): T3 (phone-chat-states) built the loading screen behind `chat === null`; on the real phone the first snapshot arrives with an empty row list, so the ChatScreen empty text is drawn instead. T7 (phone-draft-keep) keeps draft/attachments per chat id; the queue's dispose/release still revokes preview URLs on unmount while the held items keep their `previewUrl`, so the `<img>` renders broken after a remount.
- L4 (2026-12-16, maintainer, verbatim): «La previsualización sigue sin valer por favor arregla bien»
- L5 (2026-12-16, maintainer, verbatim): «otra cosa elimina eso de ya estás abierto y eso que aparece por un rato al cargar la conversación se ve feo e inentedible que aparezca eso»
- L6 (2026-12-16, maintainer screenshots): «Postulaciones trabajo» showing "Este chat todavía no tiene nada que mostrar" (empty text) and another chat showing "Ya estaba abierta" band over the loading screen.
- L7 (2026-12-16, maintainer, verbatim): «sigue pasando lo mismo de que tengo adjuntas imagenes y al responderme se eliminan» (desktop preview confirms the attachments were there; phone still loses them on a reply). Parent diagnosis: streaming snapshot rekeys the chat new-* -> session:* and Dock treated it as a different chat, evicting the held draft and revoking previews.

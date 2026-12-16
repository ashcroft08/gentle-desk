# Phone PWA polish after 0.11.0: app name, splash, read-only session screen, photo attachments

Four maintainer-reported issues on the installed phone PWA (0.11.0).

## Specs

- S1 (L1 verbatim): «te dije que la app se llame Gentle Shell» - the installed app's label must read **Gentle Shell** (manifest `name` and `short_name`), not "Gentle". The launcher/system-splash icon must be the rose on the dark background (no white square behind the rose).
- S2 (L2 verbatim): «Al abrir la app hay como un bug aparece la pantalla oscuro con el logo blanco de la app img1 y luego aparece el logo de la flor rosa al abrir la app deberia aparecer de una la rosa con la letra img2 y aqui hay que correguir se ve raro la letra de un color y la rosa de otro» - opening the app must show the rose with the wordmark directly (no white-square icon splash before it), and the splash's wordmark must look right: not clipped ("Gentle Sh", letters cut at 360 px), not pixelated, and in one color family consistent with the rose (no blue letters with a pink rose).
- S3 (L3 verbatim): «a lo que abro un chat me sale asi y abajo debo darle solo abrir para abrirlo eso no es legible en diseño y en comunicar al usuario» - opening a saved session from Historial is not legible: the read-only screen must say clearly that the chat lives on the computer and what each action does, with one obvious primary action (the current "Solo abrir" button next to "Escribe para retomar esta sesión..." and "Al enviar, se abre en tu computadora en segundo plano" is ambiguous).
- S4 (L4 verbatim): «probe lo nuevo de mandar imagenes y me salen estos errores» (screenshot: two photo tiles + «Ese tipo de archivo no se puede adjuntar. Sacalo para mandar el resto.») - attaching photos picked from the Android gallery must work: find why the type is refused (client picker/convert/upload MIME vs server magic-byte allowlist) and fix it, with tests covering the failing format.
- S5 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez (nice -n 19, -j 1, vitest --maxWorkers=2); nunca cargo test --workspace.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»
- S6: keep the standing UI rules from `odd/tasks/phone-redesign.md` (S1 design reference only / no copied markup, S2 our `theme.css` palette, S4 minimalism).
- S7 (L5, L6 verbatim): «una duda en nuevo chat no podria mandar documentos o imagenes?» «si se va hacer entonces hay donde se escribe el nuevo mensaje debe seguir el mismo diseño que en chat» - the new-chat sheet (currently workspace picker + first message only) should also let the user attach images and documents, and its message box must use the SAME composer design as the chat screen (reuse the chat composer's component/structure: clip button, tiles strip, textarea, send button, hint line), instead of a separate look. The phone has no chat id before the chat exists and `/api/new` takes `{workspace, text}`, so the server side has to accept the bounded, validated attachments with the new-chat request (or create-then-attach with the same validation as the existing upload path).

## Tasks

- T1 (S1, S2) worker: manifest name/short_name + dark maskable icon; splash shows the rose + wordmark directly with a readable, single-family colored wordmark (no clip, no pixelation). Commit: -
- T2 (S3) worker: redesign the read-only saved-session screen copy and actions so the state and the primary action are obvious. Commit: -
- T3 (S4) worker: fix the phone photo attachment refusal from the gallery. Commit: -
- T4 (S7) worker: images and documents from the new-chat sheet (same tiles/composer as the chat composer; the upload path reuses the existing validated image/document storage, bounded, app-owned folder; one security-facing change so it gets independent verification). Commit: -

## Log

- L1 (2026-12-16, maintainer, verbatim): «te dije que la app se llame Gentle Shell»
- L2 (2026-12-16, maintainer, verbatim): «Al abrir la app hay como un bug aparece la pantalla oscuro con el logo blanco de la app img1 y luego aparece el logo de la flor rosa al abrir la app deberia aparecer de una la rosa con la letra img2 y aqui hay que correguir se ve raro la letra de un color y la rosa de otro»
- L3 (2026-12-16, maintainer, verbatim): «a lo que abro un chat me sale asi y abajo debo darle solo abrir para abrirlo eso no es legible en diseño y en comunicar al usuario»
- L4 (2026-12-16, maintainer, verbatim): «probe lo nuevo de mandar imagenes y me salen estos errores»
- L5 (2026-12-16, maintainer, verbatim): «una duda en nuevo chat no podria mandar documentos o imagenes?»
- L6 (2026-12-16, maintainer, verbatim): «si se va hacer entonces hay donde se escribe el nuevo mensaje debe seguir el mismo diseño que en chat»

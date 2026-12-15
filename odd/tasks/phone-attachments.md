# Phone: send images and documents from the PWA

The phone can write, answer, stop, start and close chats, but it cannot attach anything. This feature lets the phone attach images and documents to a message, reusing the desktop's attachment paths, behind the phone admission pipeline. It is the riskiest phone power so far (it receives files), so: one artboard approved first, workers write code, an independent security verifier.

## Specs

- S1 (L1 verbatim): «una curiosidad enviar imagenes desde el celular seria posible?» - the phone can attach images to a message.
- S2 (L2 verbatim): «si es posible si y tambien documentos» - the phone can attach documents too.
- S3: Images go through the same path as a pasted screenshot on the desktop (bytes -> Images::attach_bytes, same caps and validation; never written raw to an arbitrary place) and are downscaled on the phone before upload so they travel light over Tailscale.
- S4: Documents are written only into a folder the app owns and controls, never to a path the phone chooses; bounded size, count and allowed types; the server validates every byte it accepts.
- S5: The upload is its own phone action with its own larger body bound; every other action keeps its current bound. Same admission pipeline (loopback, Host, Tailscale owner, secret prefix, same-site, content type) and action budget.
- S6 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez, con prioridad mínima (nice -n 19, -j 1, vitest --maxWorkers=2).» «Nunca cargo test --workspace; CARGO_TARGET_DIR=C:/Users/josep/dev/gentle-desk/target.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»
- S7 (maintainer, on order): the phone UI for attachments stays minimal and reuses the existing composer components; the UI phase that follows redesigns everything together.

## Tasks

Code map: L4.

- [x] T1 (S1-S5, S7) parent: ONE artboard under design/phone-attachments/; APPROVED (L7). Commit: with T2's PR
- T2 (S3, S5) worker: image upload action + desktop attach + tests. Risk: item 2. Commit: -
- [x] T3 (S4, S5) worker: `kind:"document"` beside images: strict base64 + type-based validation (PDF `%PDF-`, UTF-8/no-NUL txt/md/csv/json, ZIP with `[Content_Types].xml` in first 4 KiB for docx/xlsx, 10 MiB decoded cap); stored atomically under random UUID + safe extension in `<APPDATA>/gentle-desk/phone/attachments` (created lazily, 0600 Unix, 32-file/200 MiB folder cap refusing 507, no eviction), 7-day mtime pruning on server start and on accepted uploads, shared 8-attachment store with rekey/remove (remove deletes the owned file) and send prompt `Attached file: <real path>`; tests in `phone_upload.rs`. Risk: items 1, 2. Commit: -
- T4 (S1, S2, S7) worker: PWA clip button, picker, client downscale, chips with remove, send with text + docs. Commit: -
- T5 (S3-S5) independent security verifier over T2-T4. Commit: -
- T6 release. Commit: -

## Log

- L1 (2026-12-15, maintainer, verbatim): «una curiosidad enviar imagenes desde el celular seria posible?»
- L2 (2026-12-15, maintainer, verbatim): «si es posible si y tambien documentos»
- L3 (2026-12-15, maintainer, verbatim, on order vs the UI phase): «con eso creo que la app estaria bastante completa ya que quiero trabajar en su interfaz»; asked for advice, parent recommended attachments first with a minimal UI reusing existing components, then the UI phase over the complete app; maintainer: «dale entonces».
- L4 (2026-12-15, explorer map): images - Images holds pending attachments PER CHAT (images.rs ~:117); attach_bytes(language, chat, png) (images.rs:219-268) checks only count (MAX_IMAGES 8) and weight (MAX_TOTAL 64 MiB), NO magic-byte/dimension validation (that is only in clipboard validate_png) - the phone path must validate; any later Send for that chat picks the pending images up automatically (effects/runtime.rs:300-321 with_images), so the phone send needs no image change, only upload-before-send ordering. Documents - path-only today (attachments.rs:27-71; chips live only in Svelte; promptWithPaths appends raw paths to the text, attach.ts:65-71); the existing app-owned dir is <APPDATA>/gentle-desk/phone (no cleanup exists). Phone pipeline - MAX_BODY_BYTES 16 KiB enforced in admission::body_length BEFORE routing (admission.rs:166-188, access.rs:415-431) and again before read_body; JSON-only, UTF-8 string body (base64-in-JSON unless admission changes); a per-route larger bound needs the route known before body_length. Send is text-only (SendBody {chat,text}); documents need the server to resolve opaque upload ids to owned paths and append them to the prompt like promptWithPaths.
- L5 (2026-12-15): T1 artboard design/phone-attachments/01-attachments.html - ONE proposal, six states A-F (clip in the composer, the gallery/camera/document sheet, the strip with per-item upload progress and remove, the message in the thread, a type refusal, what the computer sees). Proposed limits shown for approval: 8 attachments per message, documents up to 10 MB of types PDF/txt/md/csv/json/docx/xlsx, documents stored in %APPDATA%/gentle-desk/phone/attachments and deleted after 7 days. Awaiting the maintainer's approval.
- L6 (2026-12-15, maintainer, canvas comment 1ctgb09a, verbatim): «quiero que manejemos minimalismo como en la imagen que te paso» (reference: a bottom sheet with large rounded square tiles, an icon and one word each - Fotos, Cámara). State B redrawn as three tiles (Fotos, Cámara, Documento) with no title and no helper text; the limits only show inside a refusal (state E). Minimalism is now a standing direction for this feature's UI and a reference for the UI phase.
- L7 (2026-12-15, maintainer): handed off "Implement the design artboard design/phone-attachments/01-attachments.html" from the canvas = approval of the single artboard (six states A-F, minimal tile sheet per L6) and of the proposed limits: 8 attachments per message; documents up to 10 MB of PDF/txt/md/csv/json/docx/xlsx; documents stored in %APPDATA%/gentle-desk/phone/attachments and deleted after 7 days. Delivery: T2 (upload route infrastructure + images) -> T3 (documents) -> T4 (PWA) -> T5 verifier -> T6 release, one PR per task with green CI, one heavy job at a time.

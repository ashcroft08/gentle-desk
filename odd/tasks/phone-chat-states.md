# Phone PWA: opening a chat from the history (read-only preview, loading, too-large session)

The maintainer designed three more artboards for the states of a phone chat
opened from the Historial (in `C:\Users\josep\dev\Rediseño pwa`)
and asked for them to be implemented before a few small fixes.

## Specs

- S1 (L1 verbatim): «Quiero que implementemos estos nuevos diseños para cuando se abre un chat en historial ya sea cuando se previsualiza o cuando no se puede, y también una pantalla de carga mientras se abre, luego de que implementes seguimos con unas pequeñas cosas que correguir»
  - `chat_solo_lectura_pc.html` — the read-only preview of a saved chat that lives on the computer (opened from Historial, before/without resuming).
  - `chat_sesion_grande_8_mib.html` — the state where the saved session is too large (over 8 MiB) and cannot be opened on the phone.
  - `chat_cargando.html` — the loading screen shown while a chat is opening.
- S2: the artboards follow the same rules as `odd/tasks/phone-redesign.md`: design reference only (no copied markup, Tailwind CDN, Material 3 palette or Google Fonts), implemented with the phone's Svelte components and `phone.css` using the app's `theme.css` tokens; minimalism is the standing direction.
- S3 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez (nice -n 19, -j 1, vitest --maxWorkers=2); nunca cargo test --workspace.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»
- S4 (artboard 1, `chat_solo_lectura_pc.html`): when a saved chat opens from the Historial (Saved.svelte, state Ready), the read-only preview follows the artboard: a strip with the eye icon and «Vista rápida · Últimos turnos» plus a «Cargar todo» button, the thread rows below, and the composer at the bottom with the hint «Escribí un mensaje para retomarlo.». «Cargar todo» maps to the existing open-on-the-computer action (`resume(..., null)` = open the full chat on the PC); the composer keeps the clip/attachments and Enviar behaviour already built (T5). Both languages mirrored (en copy).
- S5 (artboard 3, `chat_sesion_grande_8_mib.html`): when the saved session is TooLong (over 8 MiB; server `SessionRead::TooLong`), the screen follows the artboard: a centered card with the icon and heading «No se puede previsualizar aquí», body «Esta sesión supera los 8 MiB. Cargala completa para verla y seguir escribiendo.», one primary pill button «Cargar chat completo» (same open-on-the-computer action), and the composer below enabled with the hint «O escribí un mensaje para retomarlo.». No partial rows are shown. The Unreadable state keeps its honest message in the same card style. Both languages mirrored.
- S6 (artboard 2, `chat_cargando.html`): while a chat is opening (the Chat route's snapshot is still null), the screen follows the artboard: header with the best known title/context (the history row when known), the segmented tabs (Chat/Tareas/Agentes) kept, a body with `aria-busy="true"`, a spinner row «Cargando conversación...» and a pulsing skeleton (2 user bubbles on the right and 2 assistant blocks of lines, `aria-hidden`), and a disabled composer (clip, input, send disabled) with the placeholder «Escribe un mensaje...». No «Este chat todavía no tiene nada que mostrar» while loading; that empty text stays for a loaded chat with zero rows. Both languages mirrored.

## Tasks

- T1 (S1, S2) worker: read-only preview state from `chat_solo_lectura_pc.html`. Commit: 3e4a57b
- T2 (S1, S2) worker: too-large (over 8 MiB) session state from `chat_sesion_grande_8_mib.html`. Commit: 374e58c
- T3 (S1, S2) worker: chat loading screen from `chat_cargando.html`. Commit: 7e04c94

## Log

- L1 (2026-12-16, maintainer, verbatim): «Quiero que implementemos estos nuevos diseños para cuando se abre un chat en historial ya sea cuando se previsualiza o cuando no se puede, y también una pantalla de carga mientras se abre, luego de que implementes seguimos con unas pequeñas cosas que correguir»
- L2 (2026-12-16, maintainer, files): C:\Users\josep\dev\Rediseño pwa\chat_solo_lectura_pc.html, C:\Users\josep\dev\Rediseño pwa\chat_cargando.html, C:\Users\josep\dev\Rediseño pwa\chat_sesion_grande_8_mib.html

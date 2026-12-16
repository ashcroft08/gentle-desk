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

## Tasks

- T1 (S1, S2) worker: read-only preview state from `chat_solo_lectura_pc.html`. Commit: -
- T2 (S1, S2) worker: too-large (over 8 MiB) session state from `chat_sesion_grande_8_mib.html`. Commit: -
- T3 (S1, S2) worker: chat loading screen from `chat_cargando.html`. Commit: -

## Log

- L1 (2026-12-16, maintainer, verbatim): «Quiero que implementemos estos nuevos diseños para cuando se abre un chat en historial ya sea cuando se previsualiza o cuando no se puede, y también una pantalla de carga mientras se abre, luego de que implementes seguimos con unas pequeñas cosas que correguir»
- L2 (2026-12-16, maintainer, files): C:\Users\josep\dev\Rediseño pwa\chat_solo_lectura_pc.html, C:\Users\josep\dev\Rediseño pwa\chat_cargando.html, C:\Users\josep\dev\Rediseño pwa\chat_sesion_grande_8_mib.html

# Desktop: a new chat keeps the rose hero after its child learns the session path

Maintainer-reported bug on the desktop app (0.10.0): opening a new chat starts
correctly on the rose hero (view B, welcome-screen T3), then the child starts,
the chat learns its session path, and the pane collapses into an empty thread
with the composer at the bottom.

## Specs

- S1 (L1 verbatim): «arregla una cosa mas en la app de escritorio, al momento de abrir un nuevo chat no se queda con el diseño que deberia que es la flor y el chat, si no que cargan los modelos y se pasa a esto lo de escribir abajo y vacio» - a new chat must keep the rose hero + centred composer design until the user sends the first message.
- S2: the root cause is the rekey. `isNewSession` (apps/desktop/src/chat/new-session.ts) requires `isFreshChat(chat)` = the id matches `^new-\d+$`. Opening a new chat asks for the child (`EnsureStarted`, ChatPane.svelte); the child's first event reports its session file and the chat is rekeyed `new-N` -> stored session id (apps/desktop/src-tauri/src/events.rs:366, crates/app/src/chats/lifecycle.rs:126). From that push on `isFreshChat` is false while the thread is still empty, so `fresh` turns false, `<NewSession />` unmounts and the composer is drawn at the bottom of an empty thread. The fix must make view B follow the chat's own "still a new chat" fact (Rust knows the chat was allocated fresh and can carry it through the rekey, e.g. a `fresh` mark on the chat entry projected in `ViewState`) instead of the id text. A stored chat opened from the sidebar must keep today's rule: it never flashes view B while its rows load.
- S3 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez, con prioridad mínima (nice -n 19, -j 1, vitest --maxWorkers=2).» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»

## Tasks

- T1 (S1, S2) worker: carry the fresh-chat fact through the rekey (Rust contract + regenerated bindings.ts) and let `isNewSession` use it so the rose hero stays until the first own row; RED/GREEN tests both sides. Commit: 61442be

## Log

- L1 (2026-12-16, maintainer, verbatim): «arregla una cosa mas en la app de escritorio, al momento de abrir un nuevo chat no se queda con el diseño que deberia que es la flor y el chat, si no que cargan los modelos y se pasa a esto lo de escribir abajo y vacio» (with a screenshot of the empty pane and the composer at the bottom).
- L2 (2026-12-16, parent diagnosis): rekey `new-N` -> session path fires on the child's start (`EnsureStarted`), before any user message; `isNewSession` then returns false with `items.length === 0`.

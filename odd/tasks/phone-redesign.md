# Phone PWA redesign: implement the maintainer's 5 artboards

The maintainer designed the new PWA interface himself as 5 standalone HTML
files in `C:\Users\josep\dev\Rediseño pwa` (principal.html,
principal_reconectando.html, chat.html, historial.html,
notificacion_celular.html). The parent only implements them; the worker writes
the code. This is the UI phase after 0.10.0.

## Specs

- S1 (L1 verbatim): «los mockups es solo para que sigas el diseño pero no copies el codigo tal como esta eso no es optimo» - the mockups are design reference ONLY: follow their layout, hierarchy, copy and visual intent, but implement with the phone PWA's own Svelte components and `phone.css` (the `pwa-` classes), reusing what exists (projection, Composer, cards, markdown, icons). Never copy the mockups' markup, Tailwind Play CDN, Google Fonts links or inline scripts.
- S2 (L2 verbatim): «la paleta de colores es la nuestra» - ONE palette: the app's `theme.css` tokens selected by `data-theme`. Map the mockups' Material 3 roles to existing tokens (`primary`->`--accent`, `surface`/`container-*`->`--bg`/`--surface`/`--surface2`/`--border`, `error`->`--danger`, `tertiary`->`--warning`, `status-online`->`--success`). Add a token ONLY when no existing role fits, defined for every theme in `theme.css` (never a phone-only palette). The type scale, radii and spacing may follow the mockups as plain values; the phone keeps the system font stack (no Google Fonts).
- S3 (L3 verbatim, earlier session): «Para el celular decidimos que la única sección nueva del panel es Tareas (tarjeta compacta con "N de M", progreso y la tarea en curso); lo demás del panel queda en la compu.» - the phone's new Tareas section is a compact card with "N de M", progress and the task in progress; Agentes already exists; Cambios/Trabajos/Revisión stay desktop-only.
- S4 (L4 verbatim): «Minimalismo: es la dirección permanente de la PWA.»
- S5 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez (nice -n 19, -j 1, vitest --maxWorkers=2); nunca cargo test --workspace.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»
- S6 (order, parent default, maintainer did not object): principal.html -> principal_reconectando.html -> chat.html -> historial.html -> notificacion_celular.html (the last one is a reference card; the real push is drawn by Android). Two mockup defects are fixed at implementation time: `historial.html` has no `#history-search` element although its script expects one (the search pill must be drawn); `notificacion_celular.html` has no `#notif-reply-toggle` (the quick-reply toggle must work).

## Tasks

- T1 (S1, S2, S4, S5) worker: `principal.html` - the Chats home: sticky header with title + bell + new chat + connection chip, workspace pills with counts, the four status sections (te necesitan / working / unread / open) with chat cards and their menu, the Historial entry, and the four bottom sheets (notifications toggle, new chat with workspace picker + composer, attachments, chat actions). Reuse the existing phone projection/chrome; keep the mockups' visual intent with our tokens and Svelte. Commit: 2d587c8
- T2 (S1, S2) worker: `principal_reconectando.html` - the offline/reconnecting state of the same screen (subconjunto de T1). Commit: 76d12c8
- T3 (S1, S2, S3) worker: `chat.html` - conversation screen with the segmented Chat / Tareas / Agentes tabs, the Tareas compact card ("N de M", progress, in-progress task), the agent cards, the sticky composer footer with attachments. Commit: 7983394
- T4 (S1, S2, S6) worker: `historial.html` - history list filtered by project with the search pill drawn and working. Commit: 6ca036d
- T5 (S1, S2) worker: align the CONTENT of the phone push with `notificacion_celular.html` (the card style is OS-drawn and cannot be styled): chat title as title, workspace + message as body, timestamp, large icon the rose or logo, optional actions row; touches the push sender (Rust) and sw.ts with pure payload-rule tests. Commit: cad3fad

## Log

- L1 (2026-12-16, maintainer, verbatim): «una cosa los mockups es solo para que sigas el diseño pero no copies el codigo tal como esta eso no es optimo y la paleta de colores es la nuestra»
- L2 (2026-12-16, maintainer, earlier): «Para el celular decidimos que la única sección nueva del panel es Tareas (tarjeta compacta con "N de M", progreso y la tarea en curso); lo demás del panel queda en la compu.»
- L3 (2026-12-16, maintainer, earlier): «Minimalismo: es la dirección permanente de la PWA.»
- L4 (2026-12-16, maintainer, verbatim): «aahh ya, en si mas queria que siguiera el diseño del contenido de lo que se muestra eso si es posible?» - the notification content (workspace, title, message, timestamp, icon) should follow the mockup; the visual card style stays with Android. Default: workspace in the body as `Curriculum · ...`.

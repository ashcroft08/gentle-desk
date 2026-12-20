# PWA parity: close the gaps that send you back to the desktop app

Branch: `feat/pwa-parity` (from `main` after 0.22.0). Scope: the phone PWA
(`apps/desktop/phone/src`) and the phone HTTP bridge (`apps/desktop/src-tauri/src/phone`,
`apps/desktop/src-tauri/src/bridge/phone.rs`, generated phone contract).

## Specs

- **S1 (L4 verbatim, table row 1):** "Detener un agente" — "No hay StopHelper en el PWA; en escritorio está en el header del agente". The PWA agent screen offers the same stop action the desktop agent header does.
- **S2 (L4 verbatim, table row 2):** "Renombrar / borrar chat" — "ChatOptions sólo ofrece Abrir / Cerrar". The PWA chat options sheet offers rename and delete chat like desktop.
- **S3 (L4 verbatim, table row 3):** "Historial de sesiones" — "Tope de 50 sin «ver más»; búsqueda sólo por título/workspace en el cliente". History pages past 50 rows ("ver más") and searches the stored sessions, not only the loaded client rows.
- **S4 (L4 verbatim, table row 4):** "Sesión larga (>8 MiB)" — "Sólo se lee un tramo final; el «cargar completo» abre en el escritorio". A long saved session is readable on the phone in parts instead of only its tail; no "open on the computer" dead end for it.
- **S5 (L4 verbatim, table row 5):** "Workspaces" — "Nuevo chat sólo en workspaces ya conocidos; el copy te dice «abrí una carpeta en la app de escritorio»". The PWA can add/create a workspace and start a new chat in it; the "open a folder in the computer app" dead-end copy is gone.
- **S6 (L4 verbatim, table row 6):** "Modelo / effort / carpeta / contexto" — "El PWA usa los defaults de la computadora y no se pueden cambiar". The PWA shows and changes model, effort, folder and context for an open chat and for a new chat, like the desktop composer.
- **S7 (L4 verbatim, table row 7):** "Editar prompt en cola" — "Encola hasta 2 envíos pero no deja editarlos". A queued prompt can be edited or dropped on the phone like on desktop.
- **S8 (L4 verbatim, table row 8):** "Adjuntos" — "7 extensiones, docs ≤10 MB, fotos reescaladas; escritorio acepta hasta 8×64 MB". Phone attachments accept the same kinds and sizes the desktop accepts (up to 8 × 64 MB).
- **S9 (L4 verbatim, table row 9):** "Cambios / Trabajos / Revisión" — "Quedaron explícitamente sólo en escritorio en la propuesta de rediseño". The PWA panel offers these three sections (this supersedes the earlier desktop-only decision recorded in `odd/tasks/phone-redesign.md` S3: the maintainer asked for all named gaps in L4).
- **S10 (L4 verbatim, table row 10):** "Archivos, editor, búsqueda de código y terminal" — "Sin endpoints en el PWA". The PWA can browse and read files, search the workspace code and use the terminal.
- **S11 (L4 verbatim, table row 11):** "Ajustes, perfiles, cuenta, datos" — "La allowlist HTTP del PWA está cerrada a config". The PWA reaches the app's settings (including profiles, account, data/backup) with the same authority the desktop has, behind the same phone-access gate.
- **S12 (L4 verbatim, table row 12):** "Diagramas D2" — "Se muestra el código fuente, no el diagrama". A D2 diagram block renders the diagram on the phone instead of only its source.
- **S13 (L4 verbatim):** "organizalo bien e implementalo por bloques para que puedas hacer buenas revisiones y no se saltas nada de lo que me nombraste" — every S1–S12 is implemented, one reviewable block/commit at a time, nothing dropped.
- **S14 (standing project rules, from `odd/tasks/phone-redesign.md` S5):** «Vos coordinás y verificás» «UN solo trabajo pesado a la vez (… -j 1, vitest --maxWorkers=2); nunca cargo test --workspace» «main protegido: todo por PR y con el CI en verde» «Antes de decir que un cambio está aplicado, comprobarlo con un comando».

## Tasks

Blocks are sequential: each one adds routes to the phone HTTP allowlist (`apps/desktop/src-tauri/src/phone/access.rs`) — a security boundary (Risk: item 2), so each block is its own commit and every block is verified.

- T1 (S1) Block A — stop an agent from the PWA: `POST api/agent/stop` route + bridge intent `StopHelper` + stop action in the agent screen + tests + docs. Route: inline. Checks: `chat_helper_stop` 12/12, `phone_actions` 39/39, `phone` lib 37/37, vitest Agent+act green (577 phone), clippy/lint/svelte-check/fmt green; independent `gentle-ai-verify` verdict S1 MET (Risk item 2). Commit: -
- T2 (S2) Block A — rename and delete a chat from the PWA chat options: routes + intents + sheet actions + tests + docs. Route: inline. Commit: -
- T3 (S3) Block B — history load-more past 50 and server-side search of saved sessions. Route: inline. Commit: -
- T4 (S4) Block B — read a long saved session on the phone in parts (no computer dead end). Route: inline. Commit: -
- T5 (S5) Block C — add/create a workspace from the PWA and start a new chat in it; remove the desktop dead-end copy. Route: inline. Commit: -
- T6 (S6) Block C — composer controls: model, effort, folder and context for an open chat and a new chat. Route: inline. Commit: -
- T7 (S7) Block C — edit or drop a queued prompt on the phone. Route: inline. Commit: -
- T8 (S8) Block C — phone attachments at desktop limits (8 × 64 MB, same kinds). Route: inline. Commit: -
- T9 (S9) Block D — panel sections on the phone: Cambios, Trabajos, Revisión. Route: inline. Commit: -
- T10 (S10) Block E — file browser and read-only editor view on the phone. Route: inline. Commit: -
- T11 (S10) Block E — workspace code search on the phone. Route: inline. Commit: -
- T12 (S10) Block E — terminal on the phone. Route: inline. Commit: -
- T13 (S11) Block F — settings, profiles, account and data/backup on the phone. Route: inline. Commit: -
- T14 (S12) Block G — render D2 diagrams on the phone. Route: inline. Commit: -

## Log

- L1 (2026-12-20, maintainer, verbatim): Siento que a la app PWA esta incompleta que falta bastante para que se pueda ver la informacion y hacer ciertas cosas que me obligan a volver o hacerlas en la de escritorio
- L2 (2026-12-20, maintainer, verbatim): perdon continua
- L3 (2026-12-20, maintainer answer to the priority question, verbatim): organizalo bien e implementalo por bloques para que puedas hacer buenas revisiones y no se saltas nada de lo que me nombraste
- L4 (2026-12-20, accepted scope): the 12-row "PWA vs escritorio: qué falta" table the parent showed (Super YOLO session) and the maintainer adopted whole in L3; each row is quoted verbatim in S1–S12. Scope is all 12 rows, in blocks, nothing skipped.
- L5 (2026-12-20, evidence map from the explore task `mxwees8j-1-e5ph`): PWA today = Chats/Inbox, Chat (send/queue/stop/answer), Tareas (read-only, parity with desktop), Agentes (view only), Historial (capped 50, client filter), Saved session (bounded tail, >8 MiB not previewable), New chat (known workspaces), Chat options (open/close), Push sheet, attachments (7 extensions, 10 MB docs). Closed allowlist: `src-tauri/src/phone/access.rs:128-193,650-777`; action bridge `src-tauri/src/bridge/phone.rs:262-340,463-503`; desktop-only IPC evidence: `commands.rs:1870-2040` (settings), `workspace_files.rs:413-443`, `workspace_search.rs:355-357`, `chat_rename.rs:170-172`, `chat_delete.rs:118-120`, `workspace_commands.rs:26-45`, `workspace_remove.rs:270-292`, `terminal_commands.rs:20-22`, `terminal_session.rs:606-645`, `settings_commands.rs:178-207`, `notification_commands.rs:167-247`, `engram_commands.rs:211-261`. Gaps: `Agent.svelte:31-49` (no StopHelper), `ChatOptions.svelte:87-94` (open/close only), `History.svelte:9-12,74-78,183-185`, `Saved.svelte:101-125`, `newchat/NewChatSheet.svelte:137-183` + `newchat/copy.ts:42-43`, `composer/Dock.svelte:111-113,147-207`, `attachments/rules.ts:6-13`, `views.ts:6` (only chat/tasks/agents), `diagrams/DiagramBlock.svelte:2-8`.
- L6 (2026-12-20, stale docs noted): `docs/phone-access.md:43-52,68` still describes 4 screens and no queue while the code has Tareas and queueing; several `odd/tasks/phone-*.md` say `STATUS: PLANNED` or `Commit: -` although shipped. Update the phone doc with each block that changes its behavior.
- L7 (2026-12-20, T1 verify): independent `gentle-ai-verify` (task `mxwfcfi7-2-nhxa`) → S1 MET. Running probes in a scratch copy: `chat_helper_stop` 10+2, `phone_actions` 35+5, vitest Agent+act 41+8 all green. Security boundary confirmed: only `agent/stop` added (access.rs:780), GET/HEAD 405, near-miss paths 404, strict body 400, all admission layers hold, budget charged (`Spend::Actions`), cross-chat scoping both directions emits nothing. Findings folded: docs/phone-access.md's unrelated "Long-press labels" bytes restored (0x97), and the verifier's probes added as committed tests in `phone_actions.rs` (4), `chat_helper_stop.rs` (2), `Agent.test.ts` (3), `act.test.ts` (1).
- L8 (2026-12-20, working tree note): unrelated uncommitted edits by another writer exist in `apps/desktop/src/layout/{panels.ts,panels.test.ts,PanelResizer.svelte}`, `apps/desktop/src/app.css`, `apps/desktop/src/styles/shell.css`, `crates/runtime/src/app_config/layout.rs` (status panel max 560 -> 420). Never staged with pwa-parity commits.

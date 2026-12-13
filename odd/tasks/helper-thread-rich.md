# Helper thread like the chat: thinking, tool cards and the working line

The maintainer (2026-12-13), with a screenshot of a helper's thread (a wall of plain text): "que piensas de que
en el ayudante, se vea como en el chat, con el thinking, trabajando y lo del bash, igual para una mejor
comprension". Asked whether to draw an artboard first, the maintainer chose "Directo, con las piezas del
chat": reuse the chat's already-approved components (design/tool-card/01-quiet-cards.html) and judge it in
the real window.

The ground (explorer map, 2026-12-13):
- The helper thread comes ONLY from gentle-agents' published widget (`gentle-agents.activity/v1`,
  crates/gentle-core/src/helpers/parse.rs:117-132), which already carries distinct items: text, thinking,
  note, and tool calls with `call_id`, `name`, raw JSON `args` and `output`, `running`, `isError`.
- The flattening happens only at the contract edge: apps/desktop/src-tauri/src/helper_thread.rs:87-110 maps a
  tool to `Ran{name, status, args_line, output_preview}` through crates/runtime/src/helper_text/format.rs
  (args cut to 100 chars on one line, output to 12 lines / 600 chars). The thread is capped at the last 50
  items (`THREAD_ITEMS_PUSHED`).
- The chat's ReasoningRow (`{ item: ThinkingItemView }`) and ToolCard (`{ tool: ToolCallItemView }`) take pure
  props and are reusable; WorkingLine is chat-coupled (SessionModeControl dispatches SetSessionMode).
- gentle-agents publishes no durations: helper tool cards and thinking rows have none.

## Specs

- S1 The helper thread draws each item the way the chat draws its own kind: thinking as the chat's
  ReasoningRow, a tool call as the chat's ToolCard (the same quiet card, its subject from the args, its body
  from the output, running/failed states), said text as the chat's markdown, notes as today.
- S2 To do that the helper contract carries the same item shapes the chat's ChatItemView uses for thinking and
  tools (an id, raw JSON args and output bounded by the SAME limits the chat applies to its tool payloads,
  running, is_error), instead of the pre-flattened one-line strings. No duration is invented.
- S3 While the helper runs, the thread shows a working line in the chat's look (the spinner and the running
  clock), driven by the helper's own Running status - without the chat's session-mode control.
- S5 The helper thread's content column is capped at the chat's reading width (`max-width: var(--chat-max)`,
  880px, ~75 characters) and centred in its panel; the bar stays full-width.
- S6 The vocabulary users see is "Agents" / "Agentes" everywhere it said Helpers / Ayudantes: the tab, the
  working badge, the list and thread labels, the empty state and Back, in both languages. Identifiers, types,
  files and CSS classes keep their names.
- S4 Nothing else changes: the 50-item cap and its "dropped" count, the helpers list, Stop, Back, the
  follow-to-bottom rule, and the chat itself.

## Tasks

- [x] T1 (S2, S4) Rust: HelperThreadItemView gains structured Thinking and Tool variants mirroring the chat's
  views (bounded payloads like the chat's ToolPayload), helper_thread.rs builds them from parse.rs's items,
  the regenerated bindings; helper_text/format.rs stays only for what still needs it (or goes, if nothing does).
- [x] T2 (S1, S3, S4) Web: HelperThread renders ReasoningRow / ToolCard / the chat's markdown for the new items and
  a helper working line reusing WorkingLine's clock markup, with the pins in HelperThread.test.ts updated to
  the new rule.

## Log

- L1 (2026-12-13, the maintainer): the request and the "directo" ruling above.
- L2 (2026-12-13, the maintainer, verbatim): "otra cosa esta bien que ocupe todo el ancho? osea para la lectura
  del usuario". No: lines of ~160 characters are hard to read; S5 caps the column at the chat's own --chat-max.
- L3 (2026-12-13, the maintainer, verbatim): "La pestaña de ayudante, dile que le cambie el nombre a Agents en
  ingles y Agentes en español". S6: the whole visible vocabulary follows, not only the tab, so the app never mixes
  "Agentes" outside with "ayudantes" inside.
- L4 (parent, 2026-12-13): T1 and T2 DELIVERED with S5 (reading width) and S6 (Agents/Agentes), verified by the
  parent (fmt, clippy -D warnings, gentle-core/runtime/desk-app green, eslint 0, svelte-check 0, vitest 218 files).
  helper_text::format removed (no user left). Awaiting the maintainer's look in the real window.
- L5 (2026-12-13, the maintainer's real window: a finished agent with 24 tool calls showed ONE "Pensamiento"
  row). ROOT CAUSE, two of them. (1) Ours, fixed: gentle-pi's published frame (lib/agents-rpc-publisher.ts
  projectThreadItem) sends a tool item with NO callId and its args as a JSON string; parse.rs required callId, so
  every tool item was dropped by filter_map - an OLD bug (the pre-redesign thread showed only text for the same
  reason). callId is now optional, stringified args are decoded, a card without one is keyed tool-<n>.
  (2) gentle-pi's, not fixable here: the whole activity payload is bounded at 256 KiB, and when it overflows
  every task's thread is halved down to ONE item (the most recent) - a chat with many finished agents (47 in the
  maintainer's) shows one row per agent. A chat with few agents shows the full thread.
- L6 (2026-12-13): APPROVED by the maintainer in the real window ("se ve bien") with the fix for the dropped tool calls; a
  running gentle-ai-verify task drew bash cards with command + output + done state, the Pensamiento row, said text and the
  working line. PR #236 merged (squash 23da392). Feature closed.

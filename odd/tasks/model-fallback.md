# Model fallback for the chat

When the chat's model dies (quota/rate limit/outage), switch to the configured
fallback chain automatically instead of leaving the error banner until the user
switches by hand. Gentle-pi already ships the policy
(`lib/model-fallback-policy.ts`: quota, auth, rate_limit, provider_unavailable,
timeout, network → fall back; cooldowns; `fallbackNotice`); the chain lives in
`profile-fallbacks.json`, edited by the Profile tab and written through the
child's `set_config`.

## Specs

- S1 (L1 verbatim): «hay la posibilidad de que cuando use el fallback en modelo
  en el chat cambie al fallback tambien porque si no el usuario debe hacerlo
  manualmente o va a salir ese error siempre» — when the chat's model stops with
  a provider error, the desk switches to the next model of the configured chain
  automatically; the user must not have to do it by hand.
- S2: the switch is the existing in-place `set_model` on the live child
  (`crates/app/src/chip.rs:60`); the conversation is not lost and the thread
  keeps its history; the "Error del modelo" banner is replaced by the
  continuation state, not left as the final screen.
- S3: the chat shows a notice naming from → to and the cause (mirroring
  gentle-pi's `fallbackNotice`); if the active model has no chain (or the chain
  is exhausted), behaviour is exactly today's: the error banner stays.
- S4: nothing else changes — no chain editing UI, no new setting, model chip
  reflects the new model after `get_state`.

## Tasks

- T1 (S1-S4) Route: gentle-ai-worker, one commit on
  `feat/chat-model-fallback` (branch from `main`). FIRST resolve the named
  uncertainty with evidence: read gentle-pi's `lib/desktop-rpc-config.ts`,
  `lib/orchestrator-fallback.ts` and `lib/agents-runner.ts` (installed at
  C:\Users\josep\AppData\Roaming\npm\node_modules\gentle-pi) to determine
  whether the chat child already applies the fallback policy today and, if so,
  why the maintainer's quota error persisted (screenshot 2026-12-13: "Claude
  quota exceeded — rate limit (five_hour)" stayed, chat kept its old model).
  Then wire the missing side: typed provider-error handling (the child already
  advertises a `rate_limit` event — `crates/gentle-core/tests/desktop_rpc.rs:43`
  — that nothing consumes; payload shape to be read from gentle-pi), walk
  `chainFor` from the fallbacks store (gentle-core
  `rpc/config_store.rs:770-833` already mirrors it), `set_model` in place, and
  a chat notice with from → to + cause. Test-first: RED before the fix, GREEN
  after, PRESERVE the plain-error-without-chain case verbatim. Report each
  check as `<command>: <observed result>`: focused tests first, then
  `CARGO_BUILD_JOBS=2 cargo test -j 2 -p gentle-core`, `-p gentle-desk-app`,
  `cargo fmt --all --check`, `cargo clippy -j 2 --workspace --all-targets --
  -D warnings`, `cd apps/desktop && npx eslint src && npm run check` and full
  `npx vitest run`. Do not commit.

## Allowed edit surfaces

- crates/gentle-core/src
- crates/gentle-core/tests
- crates/app/src
- crates/backend/src
- apps/desktop/src-tauri/src (contract.rs, state_view.rs, intent.rs, bridge.rs)
- apps/desktop/src/contract/bindings.ts
- apps/desktop/src/thread
- apps/desktop/src/chat
- apps/desktop/src/test-support

Risk: item 3 — the shared error path of every chat gains automatic behaviour
(chains are user-configured; without a chain nothing changes). Tests plus one
independent verifier.

## Log

- L1 (2026-12-13, verbatim): «Una duda hay la posibilidad de que cuando use el
  fallback en modelo en el chat cambie al fallback tambien porque si no el
  usuario debe hacerlo manualmente o va a salir ese error siempre».
- L2 (2026-12-13, explore): dropdown = ModelChip (`composer/ModelChip.svelte`),
  model switchable in place (`set_model`, codec.rs:36); provider error is an
  untyped string from `stopReason=="error"` (chat/reducer.rs:507-520) drawn by
  `thread/ModelError.svelte`; a typed `rate_limit` event exists unused; chain
  store exists (`rpc/config_store.rs:368-386,770-833`), written by
  `SaveChatProfileChain`; gentle-pi ships the policy + notices
  (model-fallback-policy.ts, model-fallback-notice.ts).
- L3 (2026-12-13): maintainer approved doing both improvements, then release
  0.9.3.
- L4 (2026-12-13): T1 DELIVERED, S1-S4, all green (core 432, app 261, backend 269, desk-app 838, vitest 219 files,
  fmt/clippy/eslint/svelte-check clean). The uncertainty resolved: gentle-pi's walker is armed for desk chats but
  walks only the chain of the profile the CHILD resolves (session-profile-freeze), which the desk can neither see
  nor set - so the desk now owns the walk (chat_host/fallback.rs FallbackWatch on agent_settled). The
  desktop-rpc rate_limit event is subscription-usage snapshots, NOT a model failure; not consumed by design.
  Delivery shape: 2326 authored lines in 4 commits - chained/squash decision at publish.
- L5 (2026-12-13): Independent verifier: S1-S4 MET. Hardening shipped (fail-closed probe, aborted runs move
  nothing, pre-question reports answer nothing, one walk per episode). Known divergences from gentle-pi's policy,
  accepted: no model cooldown (a dead primary is retried after a working turn clears the episode; visible cost is
  one failed turn per chat reopen), the resume prompt may race a queued user prompt at the same settle, and an
  abort that never emits a final message_end would leave the failure pending (the child's agent_settled.aborted
  flag is dropped by the decoder - follow-up if it ever bites).

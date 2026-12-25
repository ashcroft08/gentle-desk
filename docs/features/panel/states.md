---
title: Panel — states
owner: gentle-desk
sources:
  - crates/gentle-core/src/rpc/panel.rs
  - crates/gentle-core/src/chat/panel.rs
  - apps/desktop/src/panel/ReviewSwitch.svelte
  - apps/desktop/src/panel/review-mode.ts
  - apps/desktop/src-tauri/src/contract.rs
verified: 6021d3e
status: current
---

# Panel — states

## Review mode values

| Enum | Values | Source |
| --- | --- | --- |
| `ReviewEffective` | `Enabled`, `Disabled`, `Unknown` | `rpc/panel.rs` |
| `ReviewSource` | `Default`, `Global`, `Clone`, `Unknown` | `rpc/panel.rs` |
| `ReviewScopeState` | `Enabled`, `Disabled`, `Unset`, `Unknown` | `rpc/panel.rs` |
| `ReviewScope` | `Clone`, `Global` (`"clone"`, `"global"`) | `rpc/panel.rs` |

An unknown or missing value is always read as `Unknown`/never as "off"
(`scope_state`, `ReviewPanel::of`).

## Review-mode change lifecycle (`ReviewChangeOutcome`)

| State | Meaning | Visible as |
| --- | --- | --- |
| `None` | The desk has not asked for a change | No switch answer shown |
| `Confirmation { enabled, scope, title, message, token }` | Child asks a human to confirm; token stays Rust-side | `status: confirmation-required` with verbatim title/message |
| `Applied { enabled, scope, changed }` | Switch written (or already had the value) | `status: applied`; `review` holds the re-read mode |
| `Refused { error }` | Child refused or request failed | `status: refused`; error code worded by the page |

| Transition | Trigger / guard | Code |
| --- | --- | --- |
| `None` → `Confirmation`/`Applied`/`Refused` | `set_review_mode` (`desk-review-set-1`) answer arrives on the widget | `fold_panel` (`chat/panel.rs`), `is_review_set_request_id` |
| `Confirmation` → `Applied`/`Refused` | User presses Confirm; `confirm_review_mode` resends with `confirmationToken` (`desk-review-set-2`) and its answer replaces the outcome | `ReviewChangeRequest::params`, `fold_panel` |
| `Confirmation` → (dismissed locally) | User cancels; `ReviewSwitch` remembers the declined key so the same box does not reopen | `ReviewSwitch.svelte::cancel` |
| any → mode changed | Child emits `review_mode_changed` | `PanelSnapshot::apply_event` (`rpc/panel.rs`) |

The page asks only: `review-mode.ts` calls the command and ignores a transport
failure, because the child's own answer travels on the next push. A second click
is blocked while a request is in flight (`ReviewSwitch.svelte` `sending`).

The repository row of the card (`ReviewSwitch.svelte`; phone
`apps/desktop/phone/src/panel/Review.svelte`) shows the effective state of this
repository (`review.effective`) and, when `scopes.clone` is `Unset`, the layer
that decided it (`review.source`: All repositories or the default). Its button
sends `set_review_mode` for scope `clone` with the opposite of that effective
state, so a repository inheriting `enabled` can be turned off on its own. When
the effective state is `Unknown` the row draws `Unknown` and its button is
disabled. The machine-wide row keeps showing the stored `scopes.global`.

## Section presence

Each panel section has three states: absent (never answered), present (parsed),
and unchanged (malformed answer ignored). A malformed answer or event leaves the
previous section intact (`fold_panel` is all-or-nothing per answer). An explicit
`review: null` in a snapshot clears `review_status`.

## Task and job marks

`TodoMark` values (`pending`, `in_progress`, `blocked`, `done`, `dropped`) group
into In progress / Pending / Completed / Dropped in `TasksTab.svelte` via
`panel/format.ts::taskGroups`. `ChangeMark::letter` maps changes to
M/A/D/R/U/?; job statuses stay the child's own words.

## Open questions

- None.

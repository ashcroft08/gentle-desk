# Phone PWA: separate the Chat / Agentes tabs from the thread

The phone chat screen's view switch (Chat / Agentes) sits directly on top of the thread text. The maintainer wants it separated like the reference look.

## Specs

- S1 (L1 verbatim): «una correccion en el diseño podemos poner esa separacion en esas pestañas asi [reference] ya que por ahora se ve asi [current]». Reference screenshot: the two tabs sit inside a bordered rounded container with clear empty space around it, separated from what follows. Current screenshot: the switch's bottom edge touches the thread text ("propias "Actividades": administración de LMS...") with no gap or divider.
- S2: Only the spacing/separation of the view switch (`.pwa-seg` in apps/desktop/phone/src/phone.css) changes, using the existing tokens from design/system.md (Phone PWA geometry). Tab labels, counts, selected state behaviour and touch targets (44px) stay as they are.

## Tasks

- [x] T1 (S1, S2) worker: `.pwa-seg` margin `10px 16px 0` -> `10px 16px` (same 10px gap below as above, existing tokens only); verified by CI (this worktree has no node_modules, so no local vitest/eslint/build). Commit: with its PR

## Log

- L1 (2026-12-15, maintainer, verbatim): «una correccion en el diseño podemos poner esa separacion en esas pestañas asi [Image#2] ya que por ahora se ve asi [Image#3]»

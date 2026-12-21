---
title: "<Feature or system>: states and transitions"
owner: "<team or role>"
sources:
  - "<state machine, reducer or status enum files>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: state model. Use D2 for the diagram and list every transition with its guard and side effect. -->

# States and transitions

```d2
direction: right
idle: idle
running: running
finished: finished
idle -> running: start
running -> finished: complete
running -> idle: cancel
```

## States

<!-- Table: state, meaning, allowed actions, invariants, source (path:Symbol). -->

## Transitions

<!-- Table: from, event/guard, to, side effects, failure handling, source (path:Symbol). -->

## Persistence

<!-- Which states are stored, which are derived, and what happens across restart. -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

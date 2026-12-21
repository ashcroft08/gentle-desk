---
title: "C4 Level 3 — Components"
owner: "<team or role>"
sources:
  - "<module directories and composition roots covered by this diagram>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: components inside one container. Diagram source is D2; keep one container per document. -->

# C4 Level 3 — Components

```d2
direction: right
entry: Entry point
service: Service
adapter: Adapter
entry -> service: calls
service -> adapter: delegates
```

## Components

<!-- For each component: responsibility, public interface, owned state, and source location (path:Symbol). -->

## Dependencies and boundaries

<!-- Allowed dependency direction, what must not be imported across boundaries, and where this is enforced. -->

## Failure modes

<!-- What happens when each dependency fails, times out or returns invalid data. -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

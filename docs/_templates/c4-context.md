---
title: "C4 Level 1 — System context"
owner: "<team or role>"
sources:
  - "<entry points and integration modules this context describes>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: system context. Diagram source is D2; keep one idea and under ~25 nodes. -->

# C4 Level 1 — System context

<!-- Purpose: who uses the system and which external systems it depends on. Ground every arrow in code or configuration. -->

```d2
direction: down
user: User
system: Gentle Desk
external: "External system"
user -> system: uses
system -> external: calls
```

## Actors

<!-- Each person or external system, its goal, and where the integration lives (path:Symbol). -->

## System responsibilities

<!-- What this system owns and what it deliberately leaves to external systems. -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

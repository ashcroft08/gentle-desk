---
title: "Feature: <name>"
owner: "<team or role>"
sources:
  - "<feature source directories and globs>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: docs/features/<name>/README.md. Reference sibling data.md, states.md and flows.md only where material. Diagrams are D2. -->

# Feature: <name>

## Purpose

<!-- The user problem this capability solves, grounded in the spec or code. -->

## C4 Level 3 view

```d2
direction: right
user: User
feature: "<name>"
deps: "Dependencies"
user -> feature: uses
feature -> deps: calls
```

## Behaviour

<!-- Main flows, inputs, outputs, limits and failure behavior. Cite path:Symbol for each claim. -->

## Related documents

<!-- Link sibling feature documents (data, states, flows), ADRs and generated contracts. -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

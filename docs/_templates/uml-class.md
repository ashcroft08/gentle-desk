---
title: "UML class view (optional extra)"
owner: "<team or role>"
sources:
  - "<domain types and interfaces this optional view covers>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: OPTIONAL UML extra, never part of the mandatory documentation set. Use it only when docs/.docs.json has "uml": true. Diagrams remain D2; no Mermaid. -->

# UML class view (optional extra)

> Optional extra: keep it out of the mandatory documentation gate and remove it if the project did not opt in via `docs/.docs.json`.

## Classes and relationships

```d2
direction: down
Entity: {
  shape: class
  id: string
}
Value: {
  shape: class
  label: string
}
Entity -> Value: has
```

## Responsibilities

<!-- For each class/type: responsibility, invariants and source location (path:Symbol). -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

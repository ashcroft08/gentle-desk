---
title: "<Feature or system>: data model"
owner: "<team or role>"
sources:
  - "<schema, model, migration and storage files>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: data model and storage. Name the owning code and the invariants it enforces. -->

# Data model

## Entities and fields

<!-- Table: entity, field, type, nullability/default, invariant, source (path:Symbol). -->

## Storage and ownership

<!-- Where data lives, who owns writes, how concurrent access is handled, and retention/deletion rules. -->

## Lifecycle and migrations

<!-- How records are created, updated, migrated and removed; backward-compatibility guarantees. -->

## Privacy and classification

<!-- Link to the data-classification document; state what is sensitive and where it may travel. -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

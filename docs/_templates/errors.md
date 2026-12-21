---
title: "Error handling and error catalogue"
owner: "<team or role>"
sources:
  - "<error types, refusal paths, handlers and user-facing message files>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: error taxonomy. Separate user-visible messages from internal details and never expose paths or secrets unexpectedly. -->

# Error handling and error catalogue

## Error model

<!-- Error types/codes, where they are defined, and how they map to HTTP status, exit codes or UI states (path:Symbol). -->

## Catalogue

<!-- Table: condition, error/code, user message, recovery, source (path:Symbol). -->

## Logging and observability

<!-- What is logged, what is redacted, and how to correlate an error with a log entry. -->

## Recovery guarantees

<!-- What state is preserved or changed when an error occurs. -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

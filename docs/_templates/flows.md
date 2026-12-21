---
title: "<Feature or system>: flows"
owner: "<team or role>"
sources:
  - "<request handlers, controllers and orchestration files>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: end-to-end flows. One D2 diagram per material flow; include failure and cancellation paths. -->

# Flows

## Flow: <name>

```d2
direction: right
client: Client
server: Server
client -> server: request
server -> client: response
```

### Steps

<!-- Ordered steps with the exact source location (path:Symbol) for each decision and side effect. -->

### Failure and cancellation

<!-- What is preserved, retried or rolled back when a step fails or is cancelled. -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

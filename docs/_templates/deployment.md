---
title: "Deployment and rollback"
owner: "<team or role>"
sources:
  - "<build, release, packaging and deployment config files>"
verified: "<7-40 character git commit hash>"
status: draft
---

<!-- Template: deployment units, environments and rollback. Ground every command and artifact path. -->

# Deployment and rollback

```d2
direction: down
artifact: Build artifact
target: Target environment
artifact -> target: released to
```

## Environments and artifacts

<!-- Table: environment, artifact(s), build command, configuration source, owner. -->

## Release procedure

<!-- Numbered, reproducible commands with expected verification output. -->

## Rollback procedure

<!-- Exact steps to restore the previous known-good artifact and verify recovery. -->

## Verification

<!-- Smoke checks, health signals and where to look when deployment fails. -->

## Open questions

<!-- TBD (owner: <role>): <unknown>. -->

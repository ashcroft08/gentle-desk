---
title: Gentle Desk documentation map
owner: gentle-desk
sources:
  - README.md
  - Cargo.toml
  - apps/desktop/package.json
  - apps/desktop/src-tauri/tauri.conf.json
  - crates/*/src/lib.rs
verified: 2bafb40
status: current
---

# Gentle Desk documentation map

Gentle Shell Desktop (`gentle-desk`) is a Windows desktop app (Tauri 2 + Svelte 5 over Rust crates) that wraps the external coding agent `gentle-shell`: it keeps workspaces and chats in a tree, streams replies, runs a status panel and embedded terminal, manages settings/profiles, and can publish itself to the maintainer's phone as a PWA over Tailscale. It does not reimplement the agent; sessions, models and sign-in stay in `gentle-shell` (`README.md`).

## Run it locally

| Step | Command |
| --- | --- |
| Rust checks | `cargo test --workspace`; `cargo clippy --workspace --all-targets -- -D warnings` |
| Web checks (`apps/desktop`) | `npm ci`; `npm run lint && npm run check && npm run test`; `npm run build` |
| Dev window | `cd apps/desktop && npx tauri dev` |
| Installer (Windows NSIS) | `node tools/runtime/prepare.mjs`, then `cd apps/desktop && npx tauri build` |

Details, prerequisites and the stand-in shell (`GENTLE_SHELL_BIN=tools/fake-gentle-shell/fake.mjs`) are in [operations/local-setup.md](operations/local-setup.md); the short version is also in [README.md](../README.md).

## Documentation system

This repository owns its documentation system. Read [AGENTS.md](../AGENTS.md) for the rules and [tools/docs/README.md](../tools/docs/README.md) for the toolkit.

- Every hand-written document under `docs/` carries front matter: `title`, `owner`, `sources`, `verified`, `status`.
- Generated documents under `docs/api/` carry the generated marker and are regenerated, never edited by hand.
- Diagrams are **D2** (`.d2` files next to the document or fenced ```d2 blocks), never Mermaid. UML is an optional extra controlled by `docs/.docs.json` (`"uml": false` by default) and never part of the mandatory docs.
- Gates (CI `docs` job): `node tools/docs/check.mjs --base origin/main --strict`, `node --test tools/docs/`, `node tools/docs/gen.mjs --check`.

## Document map

### Reference

| Document | What it covers |
| --- | --- |
| [phone-access.md](phone-access.md) | User guide for the phone PWA over Tailscale: setup, screens, actions, settings, notifications, security model, turning it off. |
| [glossary.md](glossary.md) | Domain terms (chat, session, workspace, helper/agent, job, panel, review mode, profile, engram, PWA, terminal) grounded in code. |

### Architecture

| Document | What it covers |
| --- | --- |
| [architecture/c4-context.md](architecture/c4-context.md) | C4 Level 1: actors and external systems (maintainer, phone, gentle-shell, Tailscale, GitHub Releases, Engram, D2, OS). |
| [architecture/c4-containers.md](architecture/c4-containers.md) | C4 Level 2: Svelte view, Tauri bridge, Rust crates, child processes, phone server/PWA, stores, release edge. |
| [architecture/c4-components.md](architecture/c4-components.md) | C4 Level 3: bridge/contract, reducers, chat children, session index, panel, phone bridge, terminal, files/search, notifications, updater, integrations. |
| [architecture/nfr.md](architecture/nfr.md) | Non-functional requirements observed in code: lifecycle, deadlines, bounds, performance choices, security posture, observability. |

### Security

| Document | What it covers |
| --- | --- |
| [security/auth.md](security/auth.md) | Authentication and authorization boundaries: desktop window, phone loopback server, layered admission, secret prefix, closed route allowlist, secrets handling. |
| [security/data-classification.md](security/data-classification.md) | Sensitivity classes and where data lives (config, cache, sessions, phone secrets/attachments, snapshots, push payloads). |
| [security/threat-model.md](security/threat-model.md) | Assets, trust boundaries (with D2 diagram), STRIDE-style threats and code mitigations, residual risks. |

### Operations

| Document | What it covers |
| --- | --- |
| [operations/local-setup.md](operations/local-setup.md) | Prerequisites, dev/test/build commands, launcher and home resolution, contract regeneration, docs gates, CI layout. |
| [operations/deploy-and-rollback.md](operations/deploy-and-rollback.md) | Release workflow, signing model, `latest.json` notes ordering, deployment notes, rollback paths. |
| [operations/config.md](operations/config.md) | `config.json` fields, data roots, gentle-pi config home, environment variables, validation rules. |
| [operations/errors.md](operations/errors.md) | Error surfaces: fatal banner, repair screen, notices, dialogs, updater/phone refusals, process diagnostics. |
| [operations/runbooks/release.md](operations/runbooks/release.md) | Step-by-step release procedure: six version files, bilingual release notes, PR+CI, release body/tag ordering, asset verification. |
| [operations/runbooks/phone-access.md](operations/runbooks/phone-access.md) | Enable phone access, publish with `tailscale serve`, notifications, troubleshooting, turning off, rotating the secret. |

### Architecture decision records

| ADR | Decision |
| --- | --- |
| [adr/0001-tauri-svelte-layered-crates.md](adr/0001-tauri-svelte-layered-crates.md) | Tauri 2 + Svelte desktop over one-way layered Rust crates. |
| [adr/0002-one-shell-child-per-chat.md](adr/0002-one-shell-child-per-chat.md) | One `gentle-shell --mode rpc` child per chat, with caps and idle reap. |
| [adr/0003-isolated-gentle-shell-home.md](adr/0003-isolated-gentle-shell-home.md) | Isolate gentle-desk to `~/.gentle-shell/agent` while using the machine's global gentle-shell install. |
| [adr/0004-phone-over-tailscale-loopback.md](adr/0004-phone-over-tailscale-loopback.md) | Phone access as a loopback server behind user-run `tailscale serve`, with layered admission and a closed allowlist. |
| [adr/0005-generated-ipc-contract.md](adr/0005-generated-ipc-contract.md) | Generated IPC contracts with `tauri-specta` and Cargo drift tests. |

### Feature documentation

| Feature | What it covers |
| --- | --- |
| [features/chat/README.md](features/chat/README.md) | Chats, threads, transcripts, model errors and session behaviour. |
| [features/composer/README.md](features/composer/README.md) | Prompt input, queued prompts, model/effort picks, context chip, attachments, voice dictation. |
| [features/agents/README.md](features/agents/README.md) | Helpers/agents panel, helper threads and background jobs. |
| [features/panel/README.md](features/panel/README.md) | Status panel (Tareas, Cambios, Trabajos) and file drawer; review state lives in the status-row chip popover. |
| [features/phone/README.md](features/phone/README.md) | Phone PWA live snapshots, actions, files, history, settings and Web Push. |
| [features/files/README.md](features/files/README.md) | Workspace tree, file preview/editor, media and code search. |
| [features/terminal/README.md](features/terminal/README.md) | Embedded terminal PTY sessions and "Open in terminal" actions. |
| [features/settings/README.md](features/settings/README.md) | Settings dialog sections, profiles tab, updates/usage/account, phone configuration. |

### Generated API reference

| Document | What it covers |
| --- | --- |
| [api/ipc-contract.md](api/ipc-contract.md) | Generated window IPC contract: commands, events and types from the Rust bridge. |
| [api/phone-http.md](api/phone-http.md) | Generated closed phone HTTP allowlist and PWA contract. |

Both API files are generated by `node tools/docs/gen.mjs` (do not edit by hand).

# Agent rules — gentle-desk

Gentle Desk is a Tauri 2 desktop app: Rust crates (`crates/*`, `apps/desktop/src-tauri`) and a
Svelte frontend (`apps/desktop/src`), plus the phone PWA (`apps/desktop/phone`). Layer dependencies
point one way only: `apps/desktop` -> `crates/runtime` -> `crates/app` -> `crates/backend` -> `crates/gentle-core`.
See `README.md` for the development commands and `odd/tasks/` for the decision record of each feature.

## Architecture documentation is first and automatic

This repository owns its documentation system (`tools/docs/`, templates in `docs/_templates/`,
gate in `.github/workflows/ci.yml`). It is not optional and not a separate later step.

### Before writing code

1. New or undocumented area? Run the documentation phase **before** the first source write:
   map the repository (entry points, modules, data, config, infrastructure), create or extend the
   docs under `docs/` from `docs/_templates/`, and only then implement. For a brand-new project,
   this means the whole baseline (architecture, security, operations, features, glossary) exists
   before the first line of product code.
2. `odd/tasks/<feature>.md` holds the feature spec and task list; `docs/` holds the architecture
   record. If a task changes the architecture, data, states, flows, security boundary or operations,
   the matching document is part of that task, not a follow-up.
3. Once per project, ask the user whether they want optional **UML** diagrams (class/sequence)
   and store the answer in `docs/.docs.json` (`"uml": false` by default). UML is an extra: it never
   belongs to the mandatory documentation and never blocks the gate.

### On every change

1. Update every document whose front matter `sources:` matches the files you changed, in the same
   work unit / commit / PR as the code. Set `verified` to the commit at which you checked the
   document against the code and `status: current`.
2. A decision worth recording becomes a new ADR in `docs/adr/NNNN-title.md`; never rewrite an
   accepted ADR (supersede it).
3. A new capability gets `docs/features/<name>/` (README with a C4 level-3 D2 diagram, data,
   states, flows — skip what has no material).
4. Contracts are generated, never hand-written: run `node tools/docs/gen.mjs` after changing
   `apps/desktop/src/contract/bindings.ts`, `apps/desktop/src/phone/contract.ts` or the phone HTTP
   allowlist. Files under `docs/api/` carry the generated marker; do not edit them by hand.
5. Run the gate before committing:
   - `node tools/docs/check.mjs --base origin/main --strict`
   - `node --test tools/docs/`
   - `node tools/docs/gen.mjs --check`

### Authoring rules

- **Diagrams are D2**, never Mermaid: `.d2` files next to the document or ```` ```d2 ```` fences.
  Keep one idea per diagram, under ~25 nodes.
- **Mandatory documents**: `docs/README.md` (map), `docs/glossary.md`, `docs/architecture/`
  (C4 context, containers, components, deployment, NFRs), `docs/adr/`, `docs/security/` (auth,
  data classification, threat model), `docs/operations/` (local setup, deploy/rollback, config,
  errors, runbooks), `docs/api/` (generated), `docs/features/<name>/`.
- **Front matter on every hand-written document**: `title`, `owner`, `sources`, `verified`,
  `status` (see `tools/docs/README.md`). Generated documents carry the generated marker instead.
- **Ground every statement** in a file/symbol/command (`src/x.ts:Symbol`). Never invent numbers,
  policies or intent: unknown values go to **Open questions** as `TBD (owner: …)`; anything
  inferred is marked `> Inferred: …`.
- **One fact, one place**: link instead of copying.
- **Artifacts in English** (code, comments, docs, commits); the conversation with the maintainer
  follows their language.
- **Docs change with the code**: the CI `docs` job fails a PR whose `sources:` changed without the
  document being re-verified, with a broken relative link or with an invalid D2 diagram.

## Reuse in another project

Copy `tools/docs/`, `docs/_templates/`, `docs/.docs.json` and this section of `AGENTS.md`, then run
the gate (`node tools/docs/check.mjs --strict`) and the CI `docs` job. Descriptions of the
reference system live in `tools/docs/README.md`.

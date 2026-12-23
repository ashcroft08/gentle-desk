---
title: Local development setup
owner: gentle-desk
sources:
  - README.md
  - .github/workflows/ci.yml
  - .github/workflows/ci.yml
  - Cargo.toml
  - apps/desktop/package.json
  - apps/desktop/eslint.config.js
  - apps/desktop/vitest.config.ts
  - apps/desktop/src-tauri/tauri.conf.json
  - tools/runtime/prepare.mjs
  - crates/backend/src/launcher.rs
  - apps/desktop/src-tauri/build.rs
  - apps/desktop/src-tauri/tests/contract_bindings.rs
  - apps/desktop/src-tauri/tests/phone_contract_bindings.rs
verified: a0e0075
status: current
---

# Local development setup

## Prerequisites

| Tool | Needed for | Grounding |
| --- | --- | --- |
| Rust stable + MSVC Build Tools (Windows) | All Cargo workspace crates | `README.md` "Development"; `Cargo.toml` |
| Node + npm | The web side under `apps/desktop` and Tauri CLI | `README.md` "Development"; `apps/desktop/package.json` |
| Windows 10/11 x64 | Running the Tauri desktop app (WebView2) | `README.md` "Requirements"; `apps/desktop/src-tauri/tauri.conf.json` |
| Tailscale | Phone access only; optional for development | `docs/phone-access.md` |
| D2 CLI | Rendering phone diagrams and the docs check | `apps/desktop/src-tauri/src/phone/diagram.rs`; `.github/workflows/ci.yml` docs job |
| gentle-shell (global `gentle-pi` npm install) | Real chats; optional when using `tools/fake-gentle-shell/fake.mjs` | `README.md` "First start"; `crates/backend/src/launcher.rs` |

## Commands

### Rust workspace

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

- Dev builds keep line tables only (`debug = "line-tables-only"`); use `cargo build --profile debugging` when a debugger needs variables/types (`Cargo.toml`; `README.md` "Development").
- Workspace members: `crates/gentle-core`, `crates/backend`, `crates/term`, `crates/app`, `crates/runtime`, `apps/desktop/src-tauri` (`Cargo.toml`).

### Web side (`apps/desktop`)

```sh
cd apps/desktop
npm ci
npm run lint && npm run check && npm run test
npm run build
```

- `npm run build` first builds the phone PWA (`vite build --config phone/vite.config.ts`, `vite build --config phone/vite.sw.config.ts`, `node phone/scripts/check-sw.mjs`) and then the desktop `vite build`; the Rust app embeds `apps/desktop/dist` (`apps/desktop/package.json`; `apps/desktop/src-tauri/tauri.conf.json` `frontendDist: "../dist"`).
- `npm run test` runs `vitest run`; `npm run check` runs `svelte-check --tsconfig ./tsconfig.json`; `npm run lint` runs `eslint .` (`apps/desktop/package.json`).
- The phone bundle is embedded into the Rust binary by `apps/desktop/src-tauri/build.rs` reading `apps/desktop/phone/dist`; a missing/empty bundle compiles and the server answers a placeholder page. Rebuild the phone bundle (`npm run build:phone`) before building the desktop app if you need the real PWA served.

### Run the app (development)

```sh
cd apps/desktop
npx tauri dev
```

- Tauri runs `beforeDevCommand: "npm run dev"` (Vite on `http://localhost:5173`) and opens the window (`apps/desktop/src-tauri/tauri.conf.json` `build`).
- To drive the app with the stand-in shell instead of a real `gentle-shell`, set `GENTLE_SHELL_BIN` to `tools/fake-gentle-shell/fake.mjs`; it wins over `PATH` and the npm global folder (`README.md` "For developers"; `crates/backend/src/launcher.rs`). In PowerShell: `$env:GENTLE_SHELL_BIN = "tools/fake-gentle-shell/fake.mjs"`.

### Installer (Windows NSIS)

```sh
node tools/runtime/prepare.mjs        # add --dry-run to print the pinned plan only
cd apps/desktop
npx tauri build
```

- `tools/runtime/prepare.mjs` downloads the pinned Node LTS win-x64 archive (`NODE_VERSION = v24.11.1`, sha256 verified), extracts it into `apps/desktop/src-tauri/runtime/shell/node/`, and caches it under `tools/runtime/.cache/`.
- Output: `target/release/bundle/nsis/Gentle Shell Desktop_<version>_x64-setup.exe` (`README.md` "Development"; `apps/desktop/src-tauri/tauri.conf.json`).
- `tauri.conf.json` ships `runtime/shell/node/` through `bundle.resources`; CI `tauri build --no-bundle` works with the committed placeholders (`runtime/shell/.keep`, `runtime/shell/node/.keep`).

### Generated contracts

```sh
GENTLE_DESK_REGEN_BINDINGS=1 cargo test -p gentle-desk-app --test contract_bindings
GENTLE_DESK_REGEN_PHONE_CONTRACT=1 cargo test -p gentle-desk-app --test phone_contract_bindings
```

- Debug builds also rewrite both TypeScript contract files on startup (`apps/desktop/src-tauri/src/lib.rs` `run()`).
- The committed files are `apps/desktop/src/contract/bindings.ts` and `apps/desktop/src/phone/contract.ts`.

### Documentation gates

```sh
node tools/docs/check.mjs --base origin/main --strict
node --test tools/docs/
node tools/docs/gen.mjs --check
```

- CI's `docs` job installs D2 v0.11.0, runs the toolkit tests, `gen.mjs --check` and the strict check (`AGENTS.md`; `.github/workflows/ci.yml`). Diagrams are D2 only; never Mermaid.
- The generated API docs live in `docs/api/ipc-contract.md` and `docs/api/phone-http.md`; regenerate them with `node tools/docs/gen.mjs` (do not edit by hand).

## How `gentle-shell` and its home are resolved

1. **Launcher**: `GENTLE_SHELL_BIN` when set and non-empty; otherwise `PATH` folders; otherwise the npm global folder (`%APPDATA%\npm` on Windows; on Linux `GENTLE_SHELL_BIN` and `PATH` are the only sources). A Windows `.cmd` shim is resolved to `node` plus the JS entry it points at, falling back to `cmd.exe /c` only if the shim cannot be parsed (`crates/backend/src/launcher.rs`; `crates/backend/src/dirs.rs`).
2. **Bundled Node runtime**: `runtime/shell` beside the running executable, or `GENTLE_DESK_BUNDLED_RUNTIME` when set; detected when `node/node.exe` exists (`crates/backend/src/launcher.rs`). It supplies `PATH` (node dir first) and `npm_config_prefix` to children; it is the tool that installs/updates the machine's global `gentle-shell`, not a private agent copy.
3. **Home**: every desk-launched `gentle-shell` gets `--home <GENTLE_SHELL_HOME>` when that variable is set, otherwise `--isolated`, which resolves to `<user home>/.gentle-shell/agent`; `~/.pi/agent` is never touched (`crates/backend/src/home.rs`).
4. **Missing shell**: the repair screen starts `npm install -g gentle-pi` automatically into the global npm prefix, puts `node.exe` beside the shims and adds the prefix to the user `PATH`; failure output is bounded and a retry button is offered (`apps/desktop/src-tauri/src/shell_install.rs`; `apps/desktop/src/install/MissingShell.svelte`).

## CI layout

`.github/workflows/ci.yml` runs three jobs on `windows-latest`:

| Job | What it runs |
| --- | --- |
| `check` | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace` |
| `desktop` | Node 24 setup; `npm ci`, `npm run lint`, `npm run check`, `npm run test`, `npm run build` in `apps/desktop`; `npx tauri build --no-bundle` |
| `docs` | Node 24 setup; pinned D2 v0.11.0; `node --test tools/docs/`; `node tools/docs/gen.mjs --check`; `node tools/docs/check.mjs --base origin/main --strict` |

## Open questions

- Is a Linux/macOS development target planned? TBD (owner: maintainer); CI and README assume Windows (`README.md` "Requirements"; `.github/workflows/ci.yml`).
- Should `tools/runtime/prepare.mjs` be run automatically on `npm install` or a Cargo build hook for local installer builds? TBD (owner: maintainer); today it is a manual/CI step.

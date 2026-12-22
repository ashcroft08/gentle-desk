---
title: Threat model
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/mod.rs
  - apps/desktop/src-tauri/src/phone/access.rs
  - apps/desktop/src-tauri/src/phone/admission.rs
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/phone/diagram.rs
  - apps/desktop/src-tauri/src/phone/upload.rs
  - apps/desktop/src-tauri/src/phone/files.rs
  - apps/desktop/src-tauri/src/workspace_files.rs
  - apps/desktop/src-tauri/src/workspace_search.rs
  - apps/desktop/src-tauri/src/link.rs
  - apps/desktop/src-tauri/src/path_link.rs
  - apps/desktop/src-tauri/src/terminal_session.rs
  - apps/desktop/src-tauri/src/update_run.rs
  - apps/desktop/src/update/plugin.ts
  - crates/backend/src/process.rs
  - crates/backend/src/process/tree.rs
  - crates/backend/src/engram/cli.rs
  - apps/desktop/src-tauri/src/phone/push/mod.rs
  - apps/desktop/src-tauri/src/phone/refusal.rs
  - apps/desktop/src-tauri/src/contract.rs
  - .github/workflows/release.yml
verified: 8d84ae7
status: current
---

# Threat model

Diagram source: [trust-boundaries.d2](trust-boundaries.d2).

## Assets

| Asset | Why it matters | Primary store / channel |
| --- | --- | --- |
| Conversation content | Private prompts, model replies, tool outputs and file snippets. | pi session JSONL files; in-memory chat state; phone snapshots. |
| Provider credentials and sign-in | Access to the user's model providers. | `auth.json` owned by gentle-shell; read-only by the desk. |
| Phone bridge secret prefix and VAPID private key | The phone capability and push signing identity. | `%APPDATA%\gentle-desk\phone\prefix`, `vapid-key`. |
| Push subscriptions | Browser endpoints and encryption keys; a leak enables nuisance push or metadata exposure. | `%APPDATA%\gentle-desk\phone\push-subscriptions.json`. |
| User workspace files | Source code and documents on the machine. | Workspace folders; read by the desk and optional editor save. |
| Host OS user session and installed tools | Code executed as the user (agent children, extensions, terminal, CLIs). | Child processes under the user's profile. |
| App distribution integrity | An attacker who can ship an accepted update controls the machine. | GitHub Releases, `latest.json`, updater signature, CI secrets. |

## Trust boundaries

| Boundary | What crosses it | Trust assumption |
| --- | --- | --- |
| Maintainer -> desktop window | Local Tauri commands/events. | The OS desktop session and local user account are trusted; any program running as the same user is equally trusted (statically stated in `docs/phone-access.md`). |
| Phone (tailnet) -> `tailscale serve` -> loopback HTTP | HTTPS requests carrying `Tailscale-User-Login` and Host; JSON/SSE bodies. | Tailscale identities are trusted only after the loopback peer check, the owner login equality check, the Host allowlist and the constant-time secret path check (`apps/desktop/src-tauri/src/phone/mod.rs`). |
| Desktop bridge -> child processes and CLIs | JSONL RPC over stdio, fixed CLI arguments, isolated home flags. | Child processes run with the user's full privileges; the desk assumes their executables are trusted and bounds their I/O (`crates/backend/src/process.rs`; `apps/desktop/src-tauri/src/shell_install.rs`; `apps/desktop/src-tauri/src/update_run.rs`). |
| Desktop bridge -> local files | Workspace reads/writes, session file reads, config/phone secrets. | The local filesystem is the user's; containment rules prevent model/phone input from escaping a chosen workspace. |
| App -> GitHub Releases | `latest.json` GET, installer download. | Transport is HTTPS; the updater verifies a signature with the public key embedded in `apps/desktop/src-tauri/tauri.conf.json`; the private key exists only as a CI secret. |

## Threats and mitigations (STRIDE)

| Surface | Threat (STRIDE) | Mitigation in code | Residual risk |
| --- | --- | --- | --- |
| Phone HTTP: identity | **Spoofing** — a device on the same tailnet or a local program reaches the bridge as the owner. | Loopback peer only; `Host` allowlist (loopback names + MagicDNS); `Tailscale-User-Login` must equal the owner from `tailscale status --json`; 64-hex path prefix compared in constant time (`phone/admission.rs`; `phone/prefix.rs`); wrong prefix and unknown route both return 404. | A same-user local program can read the secret file and forge the header; a tampered `tailscale` binary could report a false owner (both recorded in `docs/phone-access.md` "Residual risks"). |
| Phone HTTP: pages and requests | **Tampering / CSRF / clickjacking** — another site triggers actions through the phone browser. | Mutating requests require `Sec-Fetch-Site: same-origin` or an `Origin` naming this machine; no CORS headers; `X-Frame-Options: DENY` and `frame-ancestors 'none'`; `Referrer-Policy: no-referrer`; no generic intent or command name in bodies (`phone/admission.rs`; `phone/response.rs`; `phone/action.rs`). | Page loads are intentionally not gated on `Sec-Fetch-Site` (real phone navigation arrived cross-site), so an attacker who already has the secret URL could load read-only GETs; the secret and owner login remain required. |
| Phone HTTP: routes and inputs | **Elevation of privilege** — the phone reaches capabilities beyond viewing/chatting. | Closed route allowlist; actions map to existing reducer intents; strict JSON with duplicate-key and unknown-field refusal; no profile edit/credential/terminal/update/D2-install/phone-access routes; profile/review confirmation tokens stay Rust-side; attachments validated by bytes and stored under generated names (`phone/access.rs`; `phone/action.rs`; `phone/upload.rs`; `phone/attachments.rs`). | A bug in an allowed action's parameter validation remains a risk; each action has typed tests (`apps/desktop/src-tauri/tests/phone_*.rs`). |
| Phone HTTP: data exposure | **Information disclosure** — snapshots, files, settings or errors leak paths, secrets or private data. | Snapshots built with explicit redaction (no absolute paths, config folder, prefix, access state or credentials); settings account reasons with `/` or `\` dropped; refusals fixed text and never echo input; CSP `default-src 'none'` for API and a strict shell policy; `Cache-Control: no-store`; error responses for unknown ids are bare 404 (`phone/projection.rs`; `phone/settings.rs`; `phone/refusal.rs`; `phone/response.rs`). | Data still travels over the tailnet to a phone that holds the owner identity; the phone OS and browser are trusted. |
| Phone HTTP: resource use | **Denial of service** — a client holds connections or exhausts CPU/disk. | 16 connections, 8 KiB head / 64 headers, 10 s whole-head and whole-body budgets (slowloris), 16 KiB standard body, 90 MiB only on upload/new, 1 s/500 ms stop budgets, stream poll/close caps, 1-slot stream queues; action/push token buckets (8 burst, 200 ms / 1 s refill); saved/search/diagram concurrency caps (2) and 10 s deadlines; diagram cache 16; attachment store 32 files/200 MiB; tree 20,000 files, search 2,000 scanned files, upload 64 MiB (`phone/server.rs`; `phone/live.rs`; `phone/action.rs`; `phone/saved.rs`; `phone/search.rs`; `phone/diagram.rs`; `phone/attachments.rs`; `workspace_files.rs`; `workspace_search.rs`). | One shared action bucket means a single noisy phone can spend the budget; that is the intended single-client model. |
| Local files and workspace tools | **Tampering / path traversal** — model- or phone-provided paths read or write outside the workspace. | Workspace tree/read/save reject absolute paths, drive prefixes, `..`, controls and symlink escapes via canonical containment; writes are limited to existing UTF-8 non-binary files ≤ 512 KiB; phone paths are relative-only with the same canonical base rule; link opening restricts to plain `http`/`https` with host and no credentials; relative reply paths must stay inside the chat folder after canonicalization (`workspace_files.rs`; `workspace_search.rs`; `phone/files.rs`; `link.rs`; `path_link.rs`). | An absolute path mentioned in a reply is still opened as-is if the user clicks it; the OS opener executes its default handler. |
| Terminal PTY | **Elevation / arbitrary code** — the embedded terminal runs an interactive shell. | Terminal is desktop-only; shells start in the workspace folder with the inherited environment plus terminal variables (`TERM=xterm-256color`, `COLORTERM=truecolor`), sizes are bounded (`DEFAULT 80x24`, `MAX_COLS = 500`, `MAX_ROWS = 200`), and their process trees are stopped on window close (`terminal_session.rs`; `lib.rs`). | The terminal is a full user shell and is intentionally not sandboxed; any command the user types runs with user privileges. |
| gentle-shell children and extensions | **Arbitrary code** — the agent, its extensions and descendants can run tools and reach the network. | One child per chat with capability/working caps and idle reap; process tree kill on stop/close; bounded stderr ring; RPC decoded and bounded; child lifecycle does not grant the phone any direct RPC route (`chat_host.rs`; `process/tree.rs`; `crates/app/src/chats/store.rs`; `phone/action.rs`). | Extensions and provider bridges are third-party code running with full user privileges; the desk does not sandbox them. |
| Engram integration | **Tampering / destructive operation** — deleting memory observations. | Desktop-only commands; destructive commands require `confirmed = true`; CLI is resolved with a bounded environment and errors are mapped to a closed vocabulary (`engram_commands.rs`; `crates/backend/src/engram/cli.rs`; `crates/backend/src/engram/mod.rs`). | The Engram service itself and its auth token are outside the desk's control. |
| D2 diagram route | **Arbitrary execution / file access / DoS** — untrusted D2 source rendered by the CLI. | Source sent on stdin (never argv), fixed CLI arguments including `--allow-local-files=false`, minimal environment, no shell, stderr discarded, 10 s deadline, 2 concurrent renders, 2 MiB SVG cap, 16-entry cache, fixed refusals without paths/OS text (`phone/diagram.rs`). | The D2 CLI binary itself is trusted software installed on the machine; a compromised binary is not mitigated. |
| Updater and release chain | **Supply chain / spoofing** — serving a malicious update or tampered installer. | Updates verify the updater signature with the public key embedded in `tauri.conf.json`; private key and password are CI secrets; `createUpdaterArtifacts` is enabled only when the key exists and the build fails if a key is set but no signed artifact is produced; a tag build checks `v<version>` equals `tauri.conf.json`; publish only runs on `refs/tags/`; a by-hand `workflow_dispatch` publishes nothing (`apps/desktop/src/update/plugin.ts`; `.github/workflows/release.yml`; `README.md` "Download"). | The Windows installer is not code-signed (SignPath declined), so SmartScreen warns on install; compromise of the GitHub repository or the CI secret would defeat distribution trust. |
| Config and secret stores | **Tampering / disclosure on disk** — damage or altered config, readable secrets. | Config writes are atomic and damaged files are set aside, not overwritten; phone prefix and push files use atomic owner-only writes; malformed prefixes are regenerated; VAPID key is regenerated with subscriptions dropped if damaged (`crates/runtime/src/app_config/store.rs`; `phone/prefix.rs`; `phone/push/mod.rs`). | Windows protection relies on the user's profile ACL rather than an explicit per-file ACL (`phone/prefix.rs`). |

## Residual risks and open questions

- **Same-user attacker**: a program running as the desktop user can read the phone secret, `auth.json` and session files, and forge loopback requests; phone access adds no privilege it did not already hold (`docs/phone-access.md`).
- **Tampered local tools**: a replaced `tailscale`, `gentle-shell`, `d2`, `engram` or `git` binary is trusted; the secret path remains the guard for the phone.
- **No application log/audit trail**: actions are not audited beyond typed state and fixed refusals; whether an audit log is required is TBD (owner: maintainer).
- **Installer code signing**: TBD (owner: maintainer); the Windows installer is unsigned and relies on updater signatures for updates.
- **Third-party agent/extensions/terminal sandboxing**: TBD (owner: maintainer); none is implemented; the desk isolates its own state and the phone boundary, not the agent's process privileges.

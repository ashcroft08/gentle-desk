---
title: Deployment and rollback
owner: gentle-desk
sources:
  - .github/workflows/release.yml
  - apps/desktop/src-tauri/tauri.conf.json
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/package.json
  - apps/desktop/src-tauri/src/release.rs
  - apps/desktop/src/update/plugin.ts
  - apps/desktop/src/update/state.ts
  - tools/runtime/prepare.mjs
  - odd/tasks/updater.md
verified: c49ee24
status: current
---

# Deployment and rollback

gentle-desk ships as a Windows x64 NSIS installer built by `.github/workflows/release.yml`, with in-app updates through the Tauri updater plugin and a `latest.json` manifest attached to each GitHub release.

## Release pipeline (`.github/workflows/release.yml`)

| Step | What it does | Grounding |
| --- | --- | --- |
| Triggers | `push` on tags `v*` builds and publishes; `workflow_dispatch` builds and keeps the installer as a run artifact only — nothing is published. | `release.yml` `on:` and comments |
| Permissions | `contents: write`; runner `windows-latest`. | `release.yml` |
| Runtime prep | Runs `node tools/runtime/prepare.mjs` (pinned Node `v24.11.1` win-x64, sha256 verified) after caching `tools/runtime/.cache` by the script's hash. | `release.yml`; `tools/runtime/prepare.mjs` |
| Tag/version check | On a tag, fails unless the tag equals `v` + `apps/desktop/src-tauri/tauri.conf.json`'s `version`. | `release.yml` "Check the tag names the version of the app" |
| Build | `npm ci`; when `TAURI_SIGNING_PRIVATE_KEY` is set, writes `{"bundle":{"createUpdaterArtifacts":true}}` to a temp config file and runs `npx tauri build --config <file>`; otherwise `npx tauri build` (unsigned installer, no updater manifest). | `release.yml`; `tauri.conf.json` |
| Stage assets | Renames spaces to dots in the installer name; writes `<installer>.sha256`; locates the `.sig` next to the installer (or `.nsis.zip` + `.sig`); with a signing key but no signed artifact the build fails; writes `latest.json` with `version`, `notes`, `pub_date`, and `platforms.windows-x86_64.{signature,url}`. | `release.yml` "Stage the release files" |
| `latest.json` notes | `notes` is the **body of the GitHub release for the tag at the moment this step runs**; it falls back to `Gentle Shell Desktop <version>` when there is no release, no readable body, or a by-hand run. | `release.yml` header comment and "Stage the release files" |
| Artifact upload | Uploads the staged folder as `installer-<sha>`. | `release.yml` |
| Publish | Only on `refs/tags/*`: creates the release if missing, uploads all staged files with `--clobber` (6 attempts with backoff), then verifies the release is not a draft and holds every file. | `release.yml` "Attach the installer to the release" |

### Signing model

- **Windows code signing: none.** The installer is not code-signed; SmartScreen may warn on install, and the workflow header records that the SignPath Foundation application was declined.
- **Updater signing (separate):** Tauri updater key pair. The public key is embedded in `apps/desktop/src-tauri/tauri.conf.json` (`plugins.updater.pubkey`); the private key and password are CI secrets (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). The app verifies every update against this key and refuses one that fails (`odd/tasks/updater.md` S1; `apps/desktop/src/update/plugin.ts`).
- **Update endpoint:** `https://github.com/ashcroft08/gentle-desk/releases/latest/download/latest.json` (`tauri.conf.json`).

### Ordering that matters for what's-new notes

`latest.json`'s `notes` carry the release body of the tag. To have the intended notes embedded in a signed release, either:

1. create the GitHub release (a draft is enough) with its body **before** pushing the tag; or
2. edit the release body after the fact and **re-run the release workflow on the same tag** — the upload uses `--clobber`, so `latest.json` is overwritten with the edited body.

Without a release body, `notes` keeps the generic line. The app reads `notes` as plain text and shows them once when the app follows an update (`apps/desktop/src-tauri/src/release.rs`; `crates/runtime/src/whats_new.rs`).

## Deployment notes

- The installer is per-user NSIS (`installMode: "currentUser"`), no administrator rights required; it ships `runtime/shell/node/` beside the executable through `bundle.resources` (`tauri.conf.json`).
- `latest.json` is attached to the release, not uploaded elsewhere; GitHub's `releases/latest/download/latest.json` URL always resolves to the newest published release's asset.
- A by-hand `workflow_dispatch` never creates or updates a GitHub release, so it cannot affect installed clients' updates.

## Rollback

There is no automated rollback workflow in the repository. The supported recovery paths are:

| Situation | Recovery | Evidence / limits |
| --- | --- | --- |
| A bad release is live | Publish a fixed release with a higher version (bump version files, tag `v<version>`). The updater only offers a newer version. | `release.yml` tag check; `odd/tasks/updater.md` S2; `apps/desktop/src/update/state.ts` |
| A user needs the previous version now | Download the previous release's installer asset from GitHub Releases and install it by hand. | Releases keep every version's installer and `.sha256` (`release.yml` publishes per tag) |
| The release was published without the intended notes | Edit the release body and re-run the workflow on the same tag; `--clobber` replaces `latest.json`. | `release.yml` header comment and publish step |
| Update signing is misconfigured | A run with `TAURI_SIGNING_PRIVATE_KEY` set but no signed artifact fails before publishing. | `release.yml` stage step |
| Users' update check fails | The app shows the failure in the update notice with Retry; nothing is installed. | `apps/desktop/src/update/state.ts`; `apps/desktop/src/update/plugin.ts` |

> Inferred: GitHub's `releases/latest` endpoint ignores drafts and pre-releases; the workflow only excludes drafts explicitly in its publish verification. Confirm GitHub behavior before relying on a pre-release to stop offering a manifest.

## Open questions

- Should the release process support yanking a release (delete/mark pre-release) as a formal rollback? TBD (owner: maintainer); no workflow step does this today.
- Should the installer be code-signed eventually? TBD (owner: maintainer); currently unsigned (`.github/workflows/release.yml` header).
- Should `latest.json` notes be sourced from `RELEASE_NOTES-<version>.md` instead of the GitHub release body? TBD (owner: maintainer); today the release body is the source (`release.yml`).

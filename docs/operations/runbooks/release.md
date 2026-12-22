---
title: Runbook — Release a new version
owner: gentle-desk
sources:
  - .github/workflows/release.yml
  - apps/desktop/src-tauri/tauri.conf.json
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/package.json
  - apps/desktop/package-lock.json
  - Cargo.lock
  - RELEASE_NOTES-*.md
  - tools/runtime/prepare.mjs
verified: 71401c2
status: current
---

# Runbook — Release a new version

A release is a version bump commit, a merged PR, a GitHub release for the tag and a pushed `v<version>` tag. The release workflow builds, signs and attaches the installer and `latest.json`; see [deploy-and-rollback.md](../deploy-and-rollback.md) for the pipeline and recovery paths.

## 1. Bump the version (six files)

The release-prep commit pattern is `chore(release): prepare v<X.Y.Z>` (for example `609f8e6` for v0.24.1). It changes exactly these six files:

| File | What changes |
| --- | --- |
| `apps/desktop/src-tauri/tauri.conf.json` | Top-level `version` — the value the release tag must match. |
| `apps/desktop/src-tauri/Cargo.toml` | `[package] version` of `gentle-desk-app`. |
| `Cargo.lock` | The `gentle-desk-app` package `version`. |
| `apps/desktop/package.json` | `version`. |
| `apps/desktop/package-lock.json` | Root `version` and `packages[""].version`. |
| `RELEASE_NOTES-<X.Y.Z>.md` | New file with both languages: `What's new in <version>` followed by `Novedades en <version>` (see `RELEASE_NOTES-0.24.1.md`). |

The version must be strictly higher than the previous release; the in-app updater only offers a newer version (`odd/tasks/updater.md`).

## 2. PR and CI

1. Open a PR with the bump commit (branch `chore/release-<version>` in recent history).
2. Wait for `.github/workflows/ci.yml` to pass all three jobs: `check`, `desktop`, `docs`.
3. Merge the PR into `main`.

## 3. Prepare the GitHub release body (ordering matters)

`latest.json`'s `notes` are copied from the GitHub release body **at the moment the workflow's staging step runs**. Choose one:

- **Preferred**: create the GitHub release for the future tag as a **draft** with the release body (you can paste the English/Spanish notes from `RELEASE_NOTES-<version>.md`) **before** pushing the tag.
- Or push the tag without a release body; the workflow creates the release with a generic `Built from <sha> by the release workflow.` note. Then edit the release body to the intended notes and **re-run the release workflow on the same tag** — the upload uses `--clobber`, so `latest.json` is overwritten with the edited body.

With no readable, non-empty release body, `latest.json.notes` keeps the generic `Gentle Shell Desktop <version>` line (`release.yml` header comment).

## 4. Tag and publish

```sh
git checkout main
git pull
git tag v<X.Y.Z>
git push origin v<X.Y.Z>
```

- The tag must be exactly `v` + the version in `apps/desktop/src-tauri/tauri.conf.json`; otherwise "Check the tag names the version of the app" fails before building.
- A `workflow_dispatch` run builds the installer as an artifact only; it publishes nothing and reads no release body.

## 5. Verify the release assets

On the GitHub release page for the tag, confirm it is published (not a draft) and carries:

| Asset | Check |
| --- | --- |
| `Gentle.Shell.Desktop_<version>_x64-setup.exe` | Installer present; matches the version. |
| `Gentle.Shell.Desktop_<version>_x64-setup.exe.sha256` | SHA-256 matches the downloaded installer. |
| `Gentle.Shell.Desktop_<version>_x64-setup.exe.sig` | Present when updater signing is on (`TAURI_SIGNING_PRIVATE_KEY` set). |
| `latest.json` | `version` equals `<version>`; `notes` is the intended release body; `platforms.windows-x86_64.url` points at this tag's installer; `signature` is byte-identical to the `.sig`. |

The workflow's own publish step retries `gh release create`/`gh release upload` up to 6 times and fails unless the release exists, is not a draft and holds every staged file. A run where `TAURI_SIGNING_PRIVATE_KEY` was set but no signed artifact was produced fails before publishing.

## 6. Post-release check

- Run the previously installed app and confirm it offers the new version and verifies its signature before installing (`odd/tasks/updater.md` T4 is the historical real-cycle check).
- Confirm `https://github.com/ashcroft08/gentle-desk/releases/latest/download/latest.json` serves the new manifest (this is the endpoint in `apps/desktop/src-tauri/tauri.conf.json`).

## Open questions

- Should the release body be generated from `RELEASE_NOTES-<version>.md` by the workflow? TBD (owner: maintainer); currently the manual ordering in step 3 must be followed.
- Is a dry-run/pre-release workflow desired? TBD (owner: maintainer); `workflow_dispatch` produces artifacts but does not create a pre-release.

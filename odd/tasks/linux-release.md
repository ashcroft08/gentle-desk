# Linux release of Gentle Shell Desktop

Ship the existing Windows release plus a Linux build, with the app usable on Linux without Windows-only environment hacks.

## Specs

S1: "para subir al repo, como inicio sesion en github para que puedas subirlo y lanzar la release" — the work is pushed to origin and a release is launched through the repository's release workflow (version bump, notes, draft release body, `v<version>` tag).

S2: "si, windows y agrega para linux" — the release workflow keeps building the Windows NSIS installer and adds Linux packages for the same tag; `latest.json` keeps its Windows entry and gains the Linux one when signed.

S3: A Linux build works without `APPDATA`/`LOCALAPPDATA` exports on a stock Fedora/GNOME desktop (config, cache and skill folders follow the XDG base dirs; the Windows paths stay byte-identical on Windows).

S4: The version is strictly higher than the last release (0.26.2): `0.27.0`, with `RELEASE_NOTES-0.27.0.md` in both languages, and every doc whose `sources:` changed re-verified.

## Tasks

T1 (S3) config/cache XDG fallbacks — route writer, commit pending.
T2 (S2) Linux bundle job in `.github/workflows/release.yml` + Linux bundle targets — route writer, commit pending.
T3 (S4) version bump 0.27.0 + release notes + docs re-verify — route parent, commit pending.
T4 (S1) push branch, PR, merge, draft release, tag `v0.27.0`, verify assets — route parent, commit pending.

## Log

L1: "para subir al repo, como inicio sesion en github para que puedas subirlo y lanzar la release"
L2: "si, windows y agrega para linux"
L3: the maintainer asked not to store memory in Engram ("No guardes en engram"), so this feature has no Engram mirror.

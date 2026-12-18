# Bundled Node runtime

`tools/runtime/prepare.mjs` prepares the portable Windows Node runtime here
(gitignored except for the tracked placeholders `runtime/shell/.keep` and
`runtime/shell/node/.keep`, which keep `bundle.resources` valid on a clean
checkout):

```text
runtime/shell/
  node/                  pinned Node LTS win-x64 (node.exe, npm.cmd, node_modules/npm/...)
```

The bundle ships portable Node only, never a private gentle-pi copy: it is the
tool that installs and updates the machine's global `gentle-shell`.

`apps/desktop/src-tauri/tauri.conf.json` lists only that Node tree under
`bundle.resources` (`runtime/shell/node/` -> `runtime/shell/node/`), so the NSIS
installer places it beside the app executable in the per-user install
directory:

```text
<install dir>/Gentle Shell Desktop.exe
<install dir>/runtime/shell/node/node.exe
```

`crates/backend/src/launcher.rs` resolves the machine's global `gentle-shell`
(`GENTLE_SHELL_BIN`, then `PATH`, then `%APPDATA%\npm`), never the bundled
runtime as a shell. When `<exe dir>/runtime/shell/node` is present (overridable
for tests with `GENTLE_DESK_BUNDLED_RUNTIME`), children of the resolved global
`gentle-shell` get that Node/npm directory on `PATH` and `npm_config_prefix`
pointing at the global npm prefix, so `gentle-shell upgrade`/`update` work
without a system Node. On first run, when the global `gentle-shell` is missing,
`apps/desktop/src-tauri/src/shell_install.rs` installs `gentle-pi` into the
global npm prefix (`npm install -g gentle-pi --prefix <global prefix>`) with
this bundled Node, then copies `node.exe` beside the shims and adds the prefix
to the user `PATH` so a normal terminal can run `gentle-shell`. `release.yml`
runs the prepare script before `npx tauri build`; CI `tauri build --no-bundle`
keeps building against the committed placeholders.

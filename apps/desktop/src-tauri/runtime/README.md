# Bundled shell runtime

`tools/runtime/prepare.mjs` prepares the self-contained Windows shell runtime
here (gitignored except for `runtime/shell/.keep`):

```text
runtime/shell/
  node/                  pinned Node LTS win-x64 (node.exe, npm.cmd, node_modules/npm/...)
  app/                   local npm prefix (node_modules/gentle-pi, gentle-shell.cmd shims)
```

`apps/desktop/src-tauri/tauri.conf.json` lists that directory under
`bundle.resources` (`runtime/shell/` -> `runtime/shell/`), so the NSIS installer
places it beside the app executable in the per-user install directory:

```text
<install dir>/Gentle Shell Desktop.exe
<install dir>/runtime/shell/node/node.exe
<install dir>/runtime/shell/app/node_modules/gentle-pi/...
```

`crates/backend/src/launcher.rs` prefers `<exe dir>/runtime/shell` (overridable
for tests with `GENTLE_DESK_BUNDLED_RUNTIME`), then falls back to
`GENTLE_SHELL_BIN`, `PATH`, and `%APPDATA%\npm` for development builds that did
not run the prepare script. `release.yml` runs the prepare script before
`npx tauri build`; CI `tauri build --no-bundle` keeps building against the
committed placeholder.

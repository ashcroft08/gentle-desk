# pi health: probe the pi the update buttons really run

Reported by the maintainer from another machine (2026-11-25): with the "Mi pi" Home, the Updates pane
offered to update pi and the Gentle Shell package; the terminal that opened died with Node's
`Cannot find module '...\Local\global\v11\<hash>\node_modules\@earendil-works\pi-coding-agent\dist\bundle\cli.js'`.
That path is pnpm 11's isolated global layout (`{PNPM_HOME}/global/v11/{hash}/`): an update or
reinstall creates a new hash directory and removes the old one, so a `pi` shim that still points at the
old one is dangling. The app could not know: it offered a command for a `pi` it never ran.
Evidence on the maintainer's machine: `where pi` lists TWO shims (pnpm's and npm's), `pi --version`
prints `1.6.0` while `gentle-shell --version` reports `pi 1.6.1` (the shell's own pi), so General's pi
row (today read from the shell's output) would show 1.6.1 for a `pi` that is not the one the button runs.

## Specs

- S1 With the "Mi pi" Home (the update buttons run `pi ...`), General's pi row is read from the user's
  OWN `pi`: a bounded probe of `pi --version` (the same rules as node and git: off the window thread,
  no console window, a deadline, stdin null; spawn `NotFound` -> Missing; any other spawn error,
  non-zero exit, timeout or output without a version -> Unreadable; the version token is the first
  `digits.dots` token, e.g. `1.6.0`). With the "Separado" Home nothing changes: the row stays the
  shell's own pi from the one versions read.
- S2 Before opening the terminal for any of the three update actions under "Mi pi", the app runs that
  same probe; when it is not Installed it does NOT open the terminal and answers ONE honest line (the
  `open_terminal` error result, in both languages through the i18n catalog) that names the cause and
  points to General: ES "No se pudo ejecutar pi en esta computadora, así que no se abrió la terminal.
  Mira General para ver cómo repararlo." / EN "pi could not be run on this computer, so the terminal was
  not opened. See General for how to repair it." Under "Separado" the check is not made (those buttons
  run `gentle-shell`).
- S3 General's fix hint for pi under "Mi pi" names BOTH managers, because the app cannot know which
  one installed it: ES "Reinstala pi con `npm install -g @earendil-works/pi-coding-agent`, o con
  `pnpm add -g @earendil-works/pi-coding-agent` si lo instalaste con pnpm." / EN equivalent. Under
  "Separado" the pi hint stays as today.
- S4 Nothing else changes: the shell row, node, git, the Updates rows (their versions still come from
  the shell's read), the Separado commands and every other rule.

- S5 UNDER "MI PI", THE GENTLE SHELL ROW MEASURES THE PACKAGE THE BUTTON CHANGES. The button runs
  `pi install npm:gentle-pi@<v>`, which changes the gentle-pi PACKAGE inside the user's pi, not the global
  `gentle-shell` launcher that `gentle-shell --version` reports. So the row's installed version comes
  from, in this order: (1) the package's own `package.json` in the linked agent home
  (`<agent home>/npm/node_modules/gentle-pi/package.json`, read-only, through the existing `FileRead`
  seam; the link home is `~/.pi/agent`), then (2) the pin in that home's `settings.json` `packages`
  (`npm:gentle-pi@X`), then (3) the launcher's version as today. Under "Separado" nothing changes (the row
  stays the launcher's). The stable-version safety rule (`stable_row`) applies to whichever version is
  used. Verified on the maintainer's machine: pin 5.0.0, package 5.0.0, launcher 5.0.0 (all equal, so
  nothing to see there); the reported machine updated the package while the launcher kept an older version.

## Tasks

- T1 (S1, S2) Rust: the pi probe through the existing per-tool seam (`Reads.tools`, `ToolKind::Pi`),
  the home-aware pi row in `general_view`, the pre-flight in `open_terminal`. Route: worker.
  DONE inline in 789199b (the worker died twice). Windows note: `pi` is a `.cmd` shim, so the probe checks PATH+PATHEXT and runs `cmd /C pi --version`.
- T1b (S5) Rust: the Gentle Shell row reads the installed gentle-pi package under "Mi pi". Route: the same worker as T1. DONE inline in 789199b.
- T2 (S3) Web: the hint wording for pi under "Mi pi" (the dialog knows the home); both languages.
  Route: after T1, inline or worker. DONE inline in 789199b.

## Log

- L1 (2026-11-25, the maintainer): "en la computadora de otra persona sale para actualizar pi y
  gentle-shell el paquete en pi pero al abrir la terminal sale este error: node:internal/modules/cjs/
  loader ... Error: Cannot find module 'C:\Users\Usuario\AppData\Local\global\v11\3e4f68...\node_modules\
  @earendil-works\pi-coding-agent\dist\bundle\cli.js' ... code: 'MODULE_NOT_FOUND'". Asked what to do;
  chose: "Detectarlo y avisar (recomendado)" - General probes the real pi and the update buttons check
  it before opening the terminal.
- L2 (2026-11-25, the maintainer, from the same machine): "esta compu usa mi pi, la cosa es que actualice gentle-pi esta actualizado a 5.0.0 pero me sigue diciendo que debo actualizar gentle-shell". Parent's reading (UNVERIFIED on that machine, only the mechanism is proven in the code): the Gentle Shell row measures `gentle-shell --version` (the global launcher) while the update they ran changed the pi package. S5 added. The worker for T1 died on a provider quota error before writing; retried once.

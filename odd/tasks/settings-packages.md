# settings-packages: complete Settings review, approved Packages section and roomier panes/bash blocks

## Specs

- S1: "revisa lo de ajustes de la app cada seccion, y comparalo con gentle-shell, mejora nuestros ajustes para que sean completos como en gentle shell gpui, no aumentes secciones sin mi aprobacion, lo que si quiero que aumentes es un apartado donde se pueda instalar paquete de pi pero claro en gentle shell se lo hace cambiando el pi por gentle-shell quiero que el usuario inserte la linea para instalar y le de enter o enviar y comience a ver un bash donde se vea como se ejecuta, mejora lo funcional y diseño de ajustes ya que en algunas partes todo esta apretado y las bash tambien se ven apretadas"

## Tasks

- T1 (S1): add approved Packages section with command input, validation, execution and live bash output.
- T2 (S1): keep the eight existing sections; improve dialog/pane spacing and bash run block layout.
- T3: checks and independent verification.

## Log

- L1: "revisa lo de ajustes de la app cada seccion..." (verbatim in S1).
- L2: implemented `PackagesPane.svelte` + `packages-copy.ts`; `UiIntent::RunPackageInstall`, `UpdateRunActionView::InstallPackage`, `update_run::package_command` rewrites leading `pi`/`gentle-shell` to `gentle-shell`, allows install/remove/uninstall/list, rejects shell metacharacters/arbitrary commands; streams via existing `UpdateRunBlock` with Stop/Clear; dialog widened (960px), pane padding/cards/why spacing improved, bash card with dedicated command box, output max-height/line-height and footer spacing.
- L3: checks — `npm run check` 0, `npm run lint` 0, `npx vitest run src/settings` 45 files / 385 tests passed, `cargo test -p gentle-desk-app --test package_command` 2 passed, `cargo fmt --all -- --check` clean; verifier `mxv9gkzg-6-325x` requested baseline/spec/commands (no verdict yet).

# engram-observation-delete: drop the Sessions panel, delete single observations

Feature document for the Engram viewer cleanup: the bottom Sessions panel goes away so only the left list and the right detail stay, and single observations can be hard-deleted from the viewer.

## Specs

- S1 (user): "El apartado de abajo sesiones vamos a eliminarlo, solo dejemos el panes de la izquierda y derecha"
- S2 (user): "lo de eliminar agreguemos lo que te dije" — add per-observation deletion to the viewer: a Delete action on the selected memory, a confirmation dialog naming it, the CLI call `engram delete <obs_id> --hard`, only the dialog sends `confirmed: true`, success notice and refresh, CLI failures surfaced.
- S3 (user): "lo que deberia poderse eliminar es lo del panel izquierdo" — the deletable items are the observations (left column); the Sessions panel and its session delete are removed entirely.
- S4 (plan): no dead session code is left behind: session commands, contract types, core models/parsers, HTTP session read, CLI session delete, copy keys and their tests are removed with the panel.
- S5 (plan): the observation id travels as `f64` on the wire like every other id; the bridge validates it is a positive whole number before calling the CLI, and a blank or malformed id is refused without running the binary.
- S6 (plan): tests cover the exact delete arguments (`delete <id> --hard`), the unconfirmed refusal before touching the CLI, the delete flow in the viewer (confirmation, notice, refresh, CLI error surfaced), and the absence of the Sessions section; all existing checks stay green.

## Tasks

- [ ] T1 (S1, S3, S4) route: inline — remove the Sessions panel and all session code end to end (Svelte, API, copy, view state, Tauri commands and contract, backend HTTP/CLI, core models/parsers, tests, bindings). Commit:
- [ ] T2 (S2, S3, S5, S6) route: inline — observation delete: core args, CLI runner, bridge command with confirmation + id validation, contract binding, API seam, delete target/dialog, detail button, copy, tests. Commit:
- [ ] T3 (S6) route: inline — verification: cargo fmt/clippy/test, npm lint/check/test, independent verifier (Risk item 1). Commit:

## Log

- L1 (user): "El apartado de abajo sesiones vamos a eliminarlo, solo dejemos el panes de la izquierda y derecha, lo de eliminar agreguemos lo que te dije y otra duda se puede traducir el contenido [img#1]? otra cosa los botones a lado de donde se selecciona el proyecto en diseño lo vez bien asi o es mejor con iconos?"
- L2 (user, earlier): "creo que se implemento mal lo que deberia poderse eliminar es lo del panel izquierdo o esta bien eso de sesiones?"
- L3 (evidence, isolated `ENGRAM_DATA_DIR` with real engram 3.8.0): `engram delete 1 --hard` printed `Observation #1 hard-deleted` (exit 0); `engram delete 999 --hard` printed `engram: observation not found` (exit 1); `engram delete 2` printed `Observation #2 soft-deleted` (exit 0).

# Fix saving "Ingeniería controlada" in Perfil

Branch: `fix/controlled-save` (from `origin/main` 0.14.1). Desktop + gentle-core/runtime.

## Specs

- **S1 (verbatim):** "intente encender lo de ingenieria y al guardar sale esto" — the screenshot shows the Perfil card error line: "No se pudo guardar la ingeniería controlada. No se escribió nada." ("Could not save controlled engineering. Nothing was written.") with "1 cambio sin guardar" still pending.
  Saving the Controlled engineering (`controlledEngineering`) toggle from the Perfil panel must succeed against a real gentle-pi `profiles.json` (including existing `workflow.<profile>` entries with `orchestratorMode`), persist `workflow.<profile>.controlledEngineering: true` without losing the orchestrator mode, and show no failure notice. Diagnose why the runtime write currently fails and fix the root cause; keep the failure notice for real errors.

## Tasks

- T1 — S1 — Diagnose and fix the controlled-engineering save failure (real profiles.json shape / config store read-write / expected revision / validation), add a regression test matching the real file shape — route: worker — commit: 5b73588

## Log

- L1 (verbatim user report): "intente encender lo de ingenieria y al guardar sale esto" + screenshot message "No se pudo guardar la ingeniería controlada. No se escribió nada."
- L2 (context): feature added in 0.14.0/0.14.1 (`odd/tasks/profile-controlled.md`, commit 2e49dc5): read/write path `crates/gentle-core/src/rpc/config_store.rs` (`ProfileWorkflow`, `with_profile_controlled_engineering`, `with_profile_mode`), `crates/runtime/src/chat_runtime/profile.rs` (`save_chat_profile_controlled_engineering`, `write_profile_controlled_engineering`), `crates/app/src/input.rs` (`ChatCommand::SetChatProfileControlledEngineering`), `apps/desktop/src-tauri/src/bridge.rs` / `bridge/chat_profile.rs` (`controlled_failed`), frontend `apps/desktop/src/profile/{ProfileControlled.svelte,ProfileCard.svelte,card-draft.ts,write-intents.ts,copy.ts,controlled-copy.ts}`. Local user config exists at `C:/Users/josep/.gentle-shell/gentle-ai/profiles.json` (inspect its real workflow/profiles shape read-only; do not print or persist anything sensitive).

# agents-activity-modal: activity feed inside the Agents modal, no lateral thread drawer

## Specs

- S1: "falta aqui que al dar clic se abra lo que hace el agente como en gentle-shell gpui"
- S2: "ya vi que abre aca lo del agente pero quiero como en gentle-shell gpui"
- S3: "quiero como en gentle shell gpui que al dar clic aqui me abre lo de actividades en el mismo modal que ya tenemos hecho elimina eso de hilo que se abre"

## Tasks

- T1 (S1-S3): three tabs Agentes | Actividad | Trabajos; activity feed inside modal for selected/clicked agent and helpers popover entry; remove lateral ThreadDrawer and Abrir hilo.
- T2: checks.

## Log

- L1: implemented `AgentsDialogActivity.svelte` + `AgentActivity.svelte` using `HelperPrompt`, `HelperThreadItem`, `HelperWorkingLine` and markdown cache; helpers popover cards are buttons opening activity; row click switches to Actividad tab; `focusActivity` prop opens modal on a helper's activity.
- L2: removed `ThreadDrawer` rendering from App and "Abrir hilo" button from detail; App restarted fresh (PID 25504) after HMR; `npm run check`/`lint` 0; AgentsDialog/App.tabs/StatusChips 27 tests passing.

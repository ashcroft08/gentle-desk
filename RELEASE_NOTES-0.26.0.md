What's new in 0.26.0

Review mode (RDD) and background jobs:
- **Real RDD state in the status row.** The panel reads asked when a chat opens (`get_snapshot`, `get_changes`, `get_review_mode`, `capabilities`) now reach the child and `Settled` refreshes review mode too, so the review card shows the actual mode instead of «Sin datos».
- **Eye / eye-off chip.** The status-row chip reports whether RDD is enabled or disabled for this repository like gentle-shell-gpui: a normal eye when enabled, a crossed-out eye when disabled, with clear labels (Revisión activada / Revisión desactivada). The popover is now a single card (no nested frames). The Revisión panel tab keeps its own content (the reviews RDD produces).
- **Jobs tab shows only what is running.** The Trabajos tab lists only jobs whose status is running (finished/stopped/failed are hidden; a quiet line appears when none is running) and always draws the job's live output tail (polled every second) — no collapse/expand control. When several jobs are running they are shown as enclosed cards.
- **Detener is for agents only.** The modal footer's Detener is hidden on the Trabajos tab and only appears when a running agent can be stopped (Actividad, or a running agent selected in Agentes).
- **Cancel a running job.** A running job shows a cancel control in its detail header when the child advertises `cancel_job` (`PanelView.jobs_can_cancel`); cancelling sends `cancel_job` over the chat's desktop channel and refreshes the job list from `jobs_update`. If the child does not support it, no cancel control is drawn.

Novedades en 0.26.0

Modo de revisión (RDD) y trabajos en segundo plano:
- **Estado real de RDD en la fila de estado.** Las lecturas del panel que se piden al abrir un chat (`get_snapshot`, `get_changes`, `get_review_mode`, `capabilities`) ahora llegan al hijo y `Settled` también refresca el modo de revisión, así la tarjeta muestra el estado real en vez de «Sin datos».
- **Chip con ojo / ojo tachado.** El chip de la fila de estado informa si RDD está activado o desactivado para este repositorio, como gentle-shell-gpui: ojo normal cuando está activado, ojo tachado cuando está desactivado, con etiquetas claras (Revisión activada / Revisión desactivada). El popover quedó en una sola card (sin marcos anidados). La pestaña Revisión del panel conserva su contenido propio (las revisiones que produce RDD).
- **La pestaña Trabajos muestra solo lo que está corriendo.** Lista únicamente los jobs con estado running (los terminados/detenidos/fallidos se ocultan; si no hay ninguno se muestra una línea) y dibuja siempre la salida en vivo del job (se consulta cada segundo) — sin botón de plegar/desplegar. Si hay varios jobs corriendo se muestran como cards encerradas.
- **Detener es solo para agentes.** El botón Detener del footer del modal se oculta en la pestaña Trabajos y solo aparece cuando se puede detener un agente corriendo (Actividad, o un agente corriendo seleccionado en Agentes).
- **Cancelar un job en ejecución.** Un job corriendo muestra un botón de cancelar en la cabecera del detalle cuando el hijo anuncia `cancel_job` (`PanelView.jobs_can_cancel`); al cancelar se envía `cancel_job` por el canal de escritorio del chat y la lista se refresca con `jobs_update`. Si el hijo no lo soporta, no se muestra el botón.

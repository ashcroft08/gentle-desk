What's new in 0.26.1

Small UI polish from the review:
- **RDD chip is icon-only.** The status-row review-mode chip now shows only the eye (enabled) / crossed-out eye (disabled) icon with no text label; the state lives in the accessible name and the title tooltip (EN/ES).
- **Jobs live in the popover.** The Trabajos tab and the job detail were removed from the Agents modal (which now has only Agentes and Actividad). The composer's Trabajos popover lists only the jobs that are running (status dot, label, running · time), shows a quiet line when none runs, and offers a cancel button per job when the child advertises `cancel_job`. The jobs chip appears only while jobs run and shows the running count. No empty output box is drawn anywhere.
- **Narrow widths keep controls visible.** The file preview header now wraps onto a second line (title keeps a 64px floor, toolbar buttons never shrink) so Copiar ruta / Abrir con la app del sistema / Vista·Editar / close no longer disappear. In the composer, the model label keeps a 48px floor and the folder name a 32px floor (ellipsized, never collapsed to only their icons) and the row wraps instead of hiding controls.

Novedades en 0.26.1

Pulido de UI de la revisión:
- **Chip de RDD solo ícono.** El chip de modo de revisión de la fila de estado muestra solo el ojo (activado) / ojo tachado (desactivado), sin texto; el estado queda en el nombre accesible y en el tooltip (EN/ES).
- **Los jobs viven en el popover.** Se eliminaron la pestaña Trabajos y el detalle del job del modal de Agentes (ahora tiene solo Agentes y Actividad). El popover de Trabajos del composer lista únicamente los jobs que están corriendo (punto de estado, nombre, running · tiempo), muestra una línea cuando no hay ninguno y ofrece un botón de cancelar por job cuando el hijo anuncia `cancel_job`. El chip de jobs aparece solo mientras corren jobs y muestra esa cuenta. Ya no se dibuja ningún cuadro de salida vacío.
- **Anchos angostos sin perder controles.** La cabecera del preview de archivos ahora envuelve en una segunda línea (el título mantiene un piso de 64px y los botones no se encojen), así Copiar ruta / Abrir con la app del sistema / Vista·Editar / cerrar no desaparecen. En el composer, el label del modelo mantiene un piso de 48px y el nombre de la carpeta 32px (con elipsis, sin colapsar a solo sus íconos) y la fila envuelve en vez de esconder controles.

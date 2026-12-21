What's new in 0.25.0

Desktop polish from the review session:
- **Stable agent lists.** The Agents modal table and the Agents popover keep a fixed order by creation time; rows no longer jump around while agents work or finish.
- **Composer pasted images.** The `[img#N]` chip now occupies exactly the width of the hidden marker text, so pasting an image no longer leaves a phantom gap or a misaligned caret; a failed preview shows an icon instead of an empty tile.
- **Queued prompts and Working.** Queued prompts now sit at the top of the dock, above the status row, so the «Trabajando» + chips row stays glued to the composer box. «Trabajando» also stays visible while the running turn has a prompt queued behind it.
- **Agents › Jobs.** The Agents modal keeps the same height across the Agentes, Actividad and Trabajos tabs (it no longer shrinks when switching to Trabajos), and the job detail gains Minimize / Maximize / Restore controls to collapse or expand the output.
- **Review mode in the status popover.** A shield chip in the status row opens the «Modo de revisión» card (Este repositorio / Todos los repositorios, with state, Activar/Desactivar and the confirmation flow). The Revisión tab keeps its behaviour.
- **Profile notices.** Profile notices now have their own slot and no longer overlap or clip the Perfil header.

Architecture documentation system (project-owned, no Mermaid):
- `tools/docs/` toolkit: `check.mjs` (front matter, staleness against the base branch, broken relative links, D2 diagram compilation), `gen.mjs` (generated IPC and phone HTTP contracts), and 19 node:test tests.
- Baseline documentation for this repository: 55 documents and 40 D2 diagrams (C4 context/containers/components, NFRs, security, operations and runbooks, 5 ADRs, 8 feature folders), plus generated API contracts.
- `AGENTS.md` docs-first rules and a `docs` job in CI: a PR whose sources changed without its document re-verified, with a broken link or an invalid D2 diagram fails.
- Optional UML diagrams are a global preference asked once at init (`docs/.docs.json`, off by default).

Novedades en 0.25.0

Pulido de escritorio a partir de la revisión:
- **Listas de agentes estables.** La tabla del modal de Agentes y el popover de Ayudantes mantienen un orden fijo por creación; las filas ya no saltan mientras los agentes trabajan o terminan.
- **Imágenes pegadas en el composer.** El chip `[img#N]` ahora ocupa exactamente el ancho del marcador oculto: al pegar una imagen no queda un hueco fantasma ni el caret desalineado; si falla el preview se ve un ícono en vez de un recuadro vacío.
- **Mensajes en cola y «Trabajando».** Los prompts en cola pasan arriba de todo el dock, por encima de la fila de estado, así «Trabajando» y los íconos quedan pegados a la caja de escritura. Además «Trabajando» sigue visible mientras el turno en curso tiene un mensaje en cola.
- **Agentes › Trabajos.** El modal de Agentes mantiene la misma altura entre Agentes, Actividad y Trabajos (ya no se achica al cambiar a Trabajos) y el detalle del job suma controles Minimizar / Maximizar / Restaurar para colapsar o expandir la salida.
- **Modo de revisión en el popover de estado.** Un chip con ícono de escudo en la fila de estado abre la tarjeta «Modo de revisión» (Este repositorio / Todos los repositorios, con estado, Activar/Desactivar y el flujo de confirmación). La pestaña Revisión conserva su comportamiento.
- **Avisos en Perfil.** Los avisos del perfil tienen su propio espacio y ya no se superponen ni recortan el header de Perfil.

Sistema de documentación de arquitectura (propio del repo, sin Mermaid):
- Toolkit en `tools/docs/`: `check.mjs` (front matter, staleness contra la rama base, links relativos rotos, compilación de diagramas D2), `gen.mjs` (contratos IPC y HTTP del teléfono generados) y 19 tests con node:test.
- Documentación base del repositorio: 55 documentos y 40 diagramas D2 (C4 contexto/contenedores/componentes, NFRs, seguridad, operaciones y runbooks, 5 ADRs, 8 features), más los contratos de API generados.
- Reglas docs-first en `AGENTS.md` y job `docs` en el CI: un PR cuyas fuentes cambiaron sin reverificar su documento, con un link roto o un D2 inválido falla.
- Los diagramas UML opcionales son una preferencia global que se pregunta una vez al iniciar (`docs/.docs.json`, apagada por defecto).

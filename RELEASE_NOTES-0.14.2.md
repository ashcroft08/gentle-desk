What's new in 0.14.2
- **Saving Controlled engineering works.** Enabling "Ingeniería controlada" on a profile whose orchestrator mode is Organic failed with "No se pudo guardar la ingeniería controlada. No se escribió nada." The saved workflow entry now always keeps `orchestratorMode` (Organic included), matching what gentle-pi expects, so the switch saves and persists; the entry is still removed only when the mode is Organic and Controlled engineering is off.

Novedades en 0.14.2
- **Guardar Ingeniería controlada funciona.** Activar "Ingeniería controlada" en un perfil con modo Orgánico fallaba con "No se pudo guardar la ingeniería controlada. No se escribió nada." Ahora la entrada de workflow guardada siempre conserva `orchestratorMode` (incluido Orgánico), igual que lo espera gentle-pi, así el switch guarda y persiste; la entrada se sigue eliminando solo cuando el modo es Orgánico e Ingeniería controlada está apagada.

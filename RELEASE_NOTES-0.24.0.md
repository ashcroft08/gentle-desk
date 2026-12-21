What's new in 0.24.0

Phone PWA parity — the phone now does what used to send you back to the desktop:
- **Queued prompts.** When a chat is working, what you send waits in its queue; the PWA lists those prompts above the composer and lets you **edit** one (it goes back into the draft) or **drop** it.
- **Attachments at desktop limits.** Up to 8 files and 64 MB per file/message (the seven document types included), instead of the old 8 MB images / 10 MB documents.
- **Panel tab (Cambios · Trabajos · Revisión).** A chat's changed files with counts, its background jobs with running clocks, and its receipt-driven-development state with the On/Off switch and the child's confirmation, all read from that chat's own panel.
- **Files tab.** The workspace opens as a **collapsible folder tree** like the desktop (chevron, folder/file icons, indentation, whole list scrolls); tap a file for the read-only viewer (line numbers, sanitized markdown, binary/truncated notices), filter by path, search code with snippets, and **adopt an existing folder** as a workspace from New chat.
- **Perfil tab.** Read-only view of the chat's profile (bound/default, definitions, pins) and applying a profile/mode with the child's confirmation (token stays on the computer; editing profiles stays on the desktop).
- **Ajustes (Settings).** Appearance (theme, font, size), language, notifications, terminal/editor preferences with reset, phone push (enable/disable, devices, test), account status read-only, and export/import of the safe settings JSON. Phone access/prefix, account sign-in, installers and Engram stay on the computer.
- **D2 diagrams on the phone.** A d2 block now draws the diagram on the phone through the D2 CLI installed on the computer; if the CLI is missing the source stays visible with an install note.
- **Minimalism pass.** Secondary actions became 44px icon buttons, one filled primary action per screen, profile summaries as chips with expandable detail, compact empty states and settings rows, and a cleaner tune sheet header.

Novedades en 0.24.0

Paridad del PWA con el teléfono — lo que antes te obligaba a volver a la de escritorio ahora se hace desde el teléfono:
- **Prompts en cola.** Mientras un chat trabaja, lo que enviás espera en su cola; el PWA los lista arriba del composer y te deja **editarlos** (vuelve al borrador) o **quitarlos**.
- **Adjuntos a los límites del escritorio.** Hasta 8 archivos y 64 MB por archivo/mensaje (incluidas las siete extensiones de documentos), en vez de los viejos 8 MB de imagen / 10 MB de documento.
- **Pestaña Panel (Cambios · Trabajos · Revisión).** Los archivos cambiados con sus cuentas, los trabajos en segundo plano con su reloj, y el estado de revisión con el switch Activado/Desactivado y la confirmación del hijo, todo del panel propio de ese chat.
- **Pestaña Archivos.** El workspace se abre como **árbol de carpetas colapsable** igual que en escritorio (chevron, iconos de carpeta/archivo, sangría, scroll en toda la lista); tocás un archivo y se abre el visor de solo lectura (números de línea, markdown sanitizado, avisos de binario/truncado), filtrás por ruta, buscás código con fragmentos y podés **usar una carpeta existente** como workspace desde Nuevo chat.
- **Pestaña Perfil.** Vista de solo lectura del perfil del chat (vinculado/por defecto, definiciones, pins) y aplicar un perfil/modo con la confirmación del hijo (el token se queda en la computadora; editar perfiles sigue en escritorio).
- **Ajustes.** Apariencia (tema, tipografía, tamaño), idioma, notificaciones, preferencias de terminal/editor con restablecer, push del teléfono (activar/desactivar, dispositivos, prueba), estado de cuenta en solo lectura y exportar/importar el JSON de ajustes seguros. Acceso/prefijo del teléfono, inicio de sesión de cuenta, instaladores y Engram siguen en la computadora.
- **Diagramas D2 en el teléfono.** Un bloque d2 ahora dibuja el diagrama en el teléfono usando el D2 CLI instalado en la computadora; si falta el CLI queda la fuente visible con el aviso de instalarlo.
- **Pase minimalista.** Acciones secundarias como iconos de 44px, una sola acción primaria por pantalla, perfiles resumidos en chips con detalle desplegable, estados vacíos y filas de ajustes compactas y encabezado más limpio en la hoja de modelo.

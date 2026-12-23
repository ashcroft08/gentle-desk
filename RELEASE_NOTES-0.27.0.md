What's new in 0.27.0

- **Linux builds.** The app compiles and runs on Linux (Fedora/GNOME Wayland tested): the folder picker uses GTK, and the release workflow now publishes `.deb`, `.rpm` and `.AppImage` packages next to the Windows installer. On Linux the app follows the XDG base directories for its settings, cache and skills, so no Windows environment variables are needed.
- **D2 CLI install per OS.** Settings → General now shows the install command of your system: `winget` on Windows, `brew` on macOS, and the official D2 install script on Linux. The Install button runs exactly the command it shows.
- **No more "this chat has no process yet" toast.** A late opening confirmation for a fresh chat that had already moved to its session id no longer asks the panel for a chat that does not exist.
- **Agents modal empty state.** With no agents in the chat, the message is centred in the modal body and the footer stays at the bottom.

Novedades en 0.27.0

- **Builds para Linux.** La app compila y corre en Linux (probado en Fedora/GNOME Wayland): el selector de carpetas usa GTK, y el workflow de release ahora publica paquetes `.deb`, `.rpm` y `.AppImage` junto al instalador de Windows. En Linux la app usa los directorios base XDG para configuración, caché y skills, sin necesitar variables de entorno de Windows.
- **Instalación de D2 CLI según sistema operativo.** Settings → General ahora muestra el comando de tu sistema: `winget` en Windows, `brew` en macOS y el script oficial de D2 en Linux. El botón Instalar ejecuta exactamente el comando que muestra.
- **Se fue el toast "this chat has no process yet".** La confirmación tardía de apertura de un chat nuevo que ya había pasado a su id de sesión dejó de pedir el panel de un chat que no existe.
- **Estado vacío del modal de agentes.** Sin agentes en el chat, el mensaje queda centrado en el cuerpo del modal y el footer queda abajo.

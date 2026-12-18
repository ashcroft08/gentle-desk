What's new in 0.16.1
- **The D2 CLI installs inside Gentle Desk.** The optional D2 CLI card in Settings › General now runs winget in-app with its output streaming in the same bash block Updates uses (Stop and Clear, final state and exit code) and checks D2 again automatically when the install finishes, instead of opening a terminal window.
- **An already installed D2 is detected without restarting.** The probe looks in the current-user winget folder (`%LOCALAPPDATA%\Programs\D2\d2.exe`) before PATH, so installing D2 and pressing Recheck D2 shows Installed with its version in the running app.

Novedades en 0.16.1
- **La CLI de D2 se instala dentro de Gentle Desk.** La tarjeta opcional de D2 CLI en Ajustes › General ahora ejecuta winget dentro de la app con la salida en vivo en el mismo bloque bash que usa Actualizaciones (Stop y Clear, estado final y código de salida) y vuelve a comprobar D2 automáticamente al terminar, en vez de abrir una ventana de terminal.
- **D2 ya instalado se detecta sin reiniciar.** La sonda mira primero la carpeta de winget del usuario (`%LOCALAPPDATA%\Programs\D2\d2.exe`) antes que el PATH, así que instalar D2 y pulsar Comprobar D2 muestra Instalada con su versión en la app en ejecución.

What's new in 0.9.9
- **Phone notifications really work now.** The root cause of every missing notification was found: the phone app's background worker could not start at all (it was built as a module a service worker cannot load), so no notification could ever be shown. It is now built as a single self-contained script, and the build checks this on every release so it cannot break silently again. Open the phone app once after updating so it picks up the new worker.
- **Notifications sound every time.** A new notification for a chat replaces the previous one of the same chat (they don't pile up) and now sounds and shows again instead of replacing it silently.
- **A chat started from the phone keeps up.** After starting a new chat from the phone, the phone now follows it when the computer gives it its final name, instead of staying on "Reconnecting" forever.
- **The phone app knows it is installed.** Right after an update, the notifications bell no longer asks you to install an app that is already installed.

Novedades en 0.9.9
- **Los avisos del celular ahora sí funcionan.** Se encontró la causa de fondo de todos los avisos que no llegaban: el proceso en segundo plano de la app del celular no podía arrancar (estaba armado como un módulo que un service worker no puede cargar), así que ningún aviso se podía mostrar. Ahora se arma como un único script autónomo, y la compilación lo comprueba en cada versión para que no se vuelva a romper en silencio. Abrí la app del celular una vez después de actualizar para que tome el proceso nuevo.
- **Los avisos suenan siempre.** Un aviso nuevo de un chat reemplaza al anterior del mismo chat (no se apilan) y ahora vuelve a sonar y a mostrarse en lugar de reemplazarlo en silencio.
- **Un chat empezado desde el celular no se pierde.** Después de empezar un chat nuevo desde el celular, el celular lo sigue cuando la computadora le da su nombre definitivo, en lugar de quedarse en "Reconectando" para siempre.
- **La app del celular sabe que está instalada.** Justo después de una actualización, la campanita de avisos ya no te pide instalar una app que ya está instalada.

# composer-queued-redesign: icon composer controls, in-box images, queued prompts

The maintainer asked to redesign the composer's context and session-mode controls
as minimal icons with details in a popover (as gentle-shell-gpui does), move the
attached images inside the composer box with numbered tiles and inline marker
chips in the text, and make prompts sent while a turn runs wait above the composer
(up to two, editable) instead of being appended to the chat; editing a queued
message must restore its attached images and marker references.

## Specs (verbatim)

- S1: "ahora si aparece vamos rediseñando este apartado lo del contexto y lo del modo de sesión, hacerlo mas minimalista, mediante iconos y que aparezca un recuadro si se necesita mostrar mas infromacion 🖼 #1 🖼 #2 como en gentle-shell gpui mira como las imagenes van dentro del cuadro de texto donde se escrbe y mira como se muestran las imagene que se pegan en el texto"
- S2: "mira tambien como se maneja cuando se manda un mensaje se queda esperando arriba y no se lo manda al chat ademas se puede editar integremos asi a mi app [Image #1]  hasta dos mensajes se pueden acumular lo que si hay que corregir en la nuestra que no veo aca es que al dar a editar la imagenes adjuntas se borras y las referencias mira este es un mensaje editado [Image #2]"

## Tasks

- T1 (S1): Context control becomes an icon+percent chip inside the composer row with a details popover (used tokens, window, percent, bar); session mode trigger becomes an icon-only chip with tooltip/mode colors and its popover.
- T2 (S1): Image thumbnails render inside the composer box as numbered tiles; `[img#N]` markers render as inline chips in the text mirror.
- T3 (S2): Queue holds up to two prompts per chat, keeps them out of the transcript while waiting, and exposes them in the view for the foreground chat.
- T4 (S2): Queued rows above the composer with edit; editing removes the queued item and restores its text and attached images/marker references into the composer.

## Log

- L1: "ahora si aparece vamos rediseñando este apartado lo del contexto y lo del modo de sesión, hacerlo mas minimalista, mediante iconos y que aparezca un recuadro si se necesita mostrar mas infromacion 🖼 #1 🖼 #2 como en gentle-shell gpui mira como las imagenes van dentro del cuadro de texto donde se escrbe y mira como se muestran las imagene que se pegan en el texto"
- L2: "mira tambien como se maneja cuando se manda un mensaje se queda esperando arriba y no se lo manda al chat ademas se puede editar integremos asi a mi app [Image #1]  hasta dos mensajes se pueden acumular lo que si hay que corregir en la nuestra que no veo aca es que al dar a editar la imagenes adjuntas se borras y las referencias mira este es un mensaje editado [Image #2]"

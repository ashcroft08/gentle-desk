# Phone PWA: Spanish band, "Gentle Shell" name and an animated splash

Three maintainer-reported fixes on the phone PWA (0.10.0). They are the last fixes before the UI phase, which happens in a NEW chat with the maintainer designing the artboards.

## Specs

- S1 (L1 verbatim): «este mensaje de reconectar se puede traducir ya que la app la tecno en español pero me sale en ingles» - the reconnect band ("Reconnecting... what last arrived is still shown") shows in English although the app is in Spanish. The ES string exists in the copy dictionary ("Reconectando… lo último que llegó se sigue viendo"); the bug is the language SELECTION: find why the phone resolves EN (candidate: navigator.language or a default) and fix it so the phone follows the DESKTOP's chosen language when the snapshot carries it (fallback: navigator.language, then ES/EN logic as today). Keep every other screen in sync - if the band was hardcoded, move it to the dictionary. Testable: the language-resolution rule as a pure function.
- S2 (L2 verbatim): «la pwa puede llamar Gentle shell ya que solo aparece Gentle» - manifest name/short_name say "Gentle"; they must say "Gentle Shell" (installed name, splash text and launcher label). No visual change beyond the words.
- S3 (L3 verbatim): «al abrir la app sale primero un loco encerrado en un cuadrado blanco esa no quiero que aparezca quiero que aparezca la de la flor que aparece despues podemos añadir debajo de la flor la animacion que tenemos aqui en la de escritorio con la palabra gentle shell que sea de la misma que la flor, ahi puedes animar las letras como tenemos aqui en la de escritorio y a la flor tambien ponerle una animacion chevere» - the opening sequence must be: the rose (the flower, on the dark background) with a nice animation, and below it the "Gentle Shell" wordmark animated letter by letter like the desktop's (the desktop wordmark lives in apps/desktop/src/brand/WordMark.svelte; reuse its letter animation style). Two layers:
  - (a) The ANDROID-generated splash (the white square) is the manifest: set background_color to the dark theme value and make sure the icon Android draws is the rose (add a maskable icon with the dark background if the current one has a white one) so the system splash shows the rose on dark instead of the white square.
  - (b) The APP's own splash: an in-app animated splash screen (dark bg, animated rose, animated "Gentle Shell" wordmark below) shown by the page until the app is ready, so the letters animate after the system splash. Keep it fast (the animation must not delay readiness; it plays and fades out). Respect prefers-reduced-motion (no letter animation, static rose).
- S4 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez, con prioridad mínima (nice -n 19, -j 1, vitest --maxWorkers=2).» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»

## Tasks

- T1 (S1) worker: language selection rule (desktop language first) + band copy via dictionary + test. Commit: -
- T2 (S2, S3) worker: manifest name/background/icon + in-app animated splash reusing the desktop wordmark's letter animation + tests where structural. Commit: -
- (The UI phase happens in a NEW chat, maintainer-designed.)

## Log

- L1 (2026-12-16, maintainer, verbatim): «este mensaje de reconectar se puede traducir ya que la app la tecno en español pero me sale en ingles»
- L2 (2026-12-16, maintainer, verbatim): «la pwa puede llamar Gentle shell ya que solo aparece Gentle»
- L3 (2026-12-16, maintainer, verbatim): «al abrir la app sale primero un loco encerrado en un cuadrado blanco esa no quiero que aparezca quiero que aparezca la de la flor que aparece despues podemos añadir debajo de la flor la animacion que tenemos aqui en la de escritorio con la palabra gentle shell que sea de la misma que la flor, ahi puedes animar las letras como tenemos aqui en la de escritorio y a la flor tambien ponerle una animacion chevere»
- L4 (2026-12-16, maintainer): «luego de que arregles esto la nueva interfaz la vamos hacer en un nuevo chat» - after these fixes, the UI phase starts in a new chat (maintainer-designed artboards).

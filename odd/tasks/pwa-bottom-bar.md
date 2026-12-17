# PWA layout never goes under the Android navigation bar

Branch: `fix/pwa-bottom-bar` (from `origin/main`). Phone PWA (`apps/desktop/phone`).

## Specs

- **S1 (verbatim):** "puedes pegarte una revision de la pwa es que me percate que cuando salen opciones que elegir queda por debajo de la barra de botones, entonces eso debe estar optimizado que todo debe ocupar el espacio bien en pantalla sin ponerse debajo de la barra de botones"
  Everything on the phone PWA (in particular the question zone with options) must fit inside the visible frame above the Android system navigation bar: the question zone must shrink and scroll within the remaining space instead of pushing past the frame or sliding under the button bar, and the bottom safe-area floor must cover a three-button navigation bar even when the installed PWA reports `env(safe-area-inset-bottom)` as 0.

## Tasks

- T1 — S1 — Make `.pwa-ask` shrinkable inside the frame (flex-shrink + min-height: 0, bounded scroll) and raise the `--pwa-bottom` floor to clear the three-button nav bar; keep the dock, sheets, full-screen editor and summary intact; update tests — route: worker — commit: e54e605

## Log

- L1 (verbatim user request):
  puedes pegarte una revision de la pwa es que me percate que cuando salen opciones que elegir queda por debajo de la barra de botones, entonces eso debe estar optimizado que todo debe ocupar el espacio bien en pantalla sin ponerse debajo de la barra de botones
- L2 (evidence diagnosis): `.pwa-app` (`apps/desktop/phone/src/phone.css:65-75`) is a `100dvh` flex column padded with `--pwa-top/--pwa-bottom`; `--pwa-bottom` floor is only `20px` (`phone.css:52-61`), smaller than an Android three-button nav bar when an installed PWA reports `env(safe-area-inset-bottom)` = 0. AskZone sits in flow inside `.pwa-view` (`screens/ChatBody.svelte:67` -> `Chat.svelte:121`, sibling of `.pwa-thread-wrap`), and `.pwa-ask` is `flex: none` (`shrink 0`) with a viewport-relative `max-height: 60dvh` (`phone.css:1330-1343`): when header/band/chips + 60dvh + shell padding exceed 100dvh, the ask zone overflows across `.pwa-app`'s bottom padding into the clipped viewport edge, so bottom options sit under the nav bar (`app.css:16-26,75-83` clip at viewport). Tests pinning current values: `phone/src/phone-styles.test.ts:58-63` (`--pwa-bottom: max(env(safe-area-inset-bottom, 0px), 20px)` and `:root --pwa-bottom: 20px`), `phone/src/frame.test.ts:107-110` (same 20px regex, `.pwa-dock` padding `8px 12px 6px`), `phone/src/ask-styles.test.ts:24-27` (max-height/overflow rules); `frame.test.ts` requires exactly one rule body per selector.

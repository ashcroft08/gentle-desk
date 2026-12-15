# Model picker clipped on the left

The composer's model picker popover ("Buscar modelos...") opens partly outside the chat column and its left part is cut off.
Small fix, its own PR, before Web Push.

## Specs

- S1: The maintainer's screenshot shows the popover opened from the composer chip "Claude Sonnet 5.5 1M": the search field reads "odelos..." and every model name loses its first letters ("ble 5.2 1M", "us 5.5 1M"), cut at the sidebar's right edge. The whole popover (search field, names, provider column) must be visible inside the window, at any window width the app supports and with the side panel open or closed.
- S2: Nothing else about the picker changes: same content, order, keyboard behaviour and look.

## Tasks

- T1 (S1, S2) worker: find why the popover overflows to the left (anchor/alignment, overflow:hidden ancestor, or the sidebar stacking over it), fix it in the composer, add a focused test where the positioning logic is testable. Commit: ae944f6

## Log

- L1 (2026-12-15, maintainer, verbatim answer to "¿Qué hago con eso?" about the screenshot): «Arreglo chico aparte, ya»

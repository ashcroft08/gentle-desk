<script lang="ts">
  // The history's own glyph (phone-sessions S1, artboard comment 9mwxnzk4): a
  // clock with the arrow that turns back - an open ring at the upper left, the
  // arrow into it, and the hands. It marks the row that OPENs the history and
  // every row of the history, in the same 20px slot the inbox's state marks take,
  // so a saved session is never mistaken for a chat that is open.
  //
  // It lives here and not in the window's icon set (`src/icons`): no screen of the
  // desktop draws it, and the phone's build carries its own drawings
  // (`phone.css`'s `pwa-` classes are its own for the same reason).
  let { size = 20 }: { size?: number } = $props()
</script>

<svg class="pwa-hist" width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
  <path d="M12 3.6A8.4 8.4 0 1 1 3.6 12" />
  <path d="M12 1.7 9.5 3.6 12 5.5" />
  <path d="M12 7.6V12l3.2 1.9" />
</svg>

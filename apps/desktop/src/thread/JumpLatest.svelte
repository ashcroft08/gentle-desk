<script lang="ts">
  // The jump-to-latest arrow (thread-navigation T2, S1): a real button, in the
  // centre of the thread's bottom edge, above the composer. The thread draws it
  // ONLY while the reader is not following the bottom - it reads the boolean
  // `thread/scroll.ts` already decides, and invents no second rule - so nothing
  // here knows what following means.
  //
  // On it sits the count of the rows that arrived below while it showed: a
  // NUMBER, never colour alone, and the same number in its accessible name
  // ("Jump to latest (3 new)"). The bubble above it is the house's tooltip drawn
  // with `data-tip`, because the composer sits right under the button.
  //
  // Its class names are its own (`jump-latest`, `unread-count`), never one of
  // app.css's, and every value is a theme.css token.
  import { language } from '../i18n/language.svelte'
  import { threadCopy } from './copy'

  let {
    unread = 0,
    onpress,
  }: {
    /** How many rows arrived below while the arrow showed (S1). */
    unread?: number
    /** Back to the last message: the thread owns the scrolling and the follow flag. */
    onpress: () => void
  } = $props()

  /** The arrow's words in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))

  /** What it says it does, count included: the count is never colour alone. */
  const label = $derived(unread > 0 ? copy.jumpLatestNew(unread) : copy.jumpLatest)
</script>

<button
  class="jump-latest"
  type="button"
  aria-label={label}
  data-tip={copy.jumpLatest}
  onclick={onpress}
>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 5v14" />
    <path d="m5 12 7 7 7-7" />
  </svg>
  {#if unread > 0}
    <span class="unread-count" aria-hidden="true">{unread}</span>
  {/if}
</button>

<style>
  /* Bottom centre of the thread's own box, which is the wrapper the thread
     draws: the composer dock sits under it, so 10 px is clear of both. */
  .jump-latest {
    position: absolute;
    left: 50%;
    bottom: 10px;
    transform: translateX(-50%);
    z-index: 6;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--surface2);
    color: var(--muted);
    cursor: pointer;
    transition:
      border-color 120ms ease,
      color 120ms ease;
  }

  .jump-latest:hover {
    background: var(--surface2);
    color: var(--text);
  }

  .jump-latest:focus-visible {
    border-color: var(--accent);
    color: var(--text);
  }

  .jump-latest svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* The house's tooltip, ABOVE the button: the composer is right below it. */
  .jump-latest[data-tip]::after {
    content: attr(data-tip);
    position: absolute;
    bottom: calc(100% + 8px);
    left: 50%;
    transform: translateX(-50%);
    background: var(--text);
    color: var(--bg);
    font-size: 12px;
    line-height: 1;
    padding: 6px 8px;
    border-radius: 6px;
    white-space: nowrap;
    opacity: 0;
    pointer-events: none;
    z-index: 20;
  }

  .jump-latest[data-tip]:hover::after,
  .jump-latest[data-tip]:focus-visible::after {
    opacity: 1;
  }

  /* The count of what arrived: the accent, a number, and a ring in the app's own
     background so it reads over the button's edge. */
  .unread-count {
    position: absolute;
    top: -5px;
    right: -5px;
    min-width: 16px;
    height: 16px;
    padding: 0 4px;
    border-radius: 999px;
    background: var(--accent);
    color: var(--bg);
    font-size: 11px;
    font-weight: 600;
    line-height: 16px;
    text-align: center;
    font-variant-numeric: tabular-nums;
    box-shadow: 0 0 0 2px var(--bg);
  }

  @media (prefers-reduced-motion: reduce) {
    .jump-latest {
      transition: none;
    }
  }
</style>

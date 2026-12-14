<script lang="ts">
  // The settings' copy button: the whole control is ONE button that becomes its own
  // confirmation - "✓ Copied" - for about a second and a half, in place, so nothing
  // covers the line it copied and no toast takes the reader's eyes off it.
  //
  // The word is also what a screen reader hears, through one polite live region
  // beside the button: the button's own accessible name stays the action ("Copy"),
  // so nothing changes under a reader's focus while the visible word does. A copy
  // the system refused says so in the same place, and returns the same way.
  import { onDestroy } from 'svelte'
  import { language } from '../i18n/language.svelte'
  import { copySaid } from '../thread/said.svelte'
  import { copyFeedbackCopy } from './copy'
  import { createCopyFeedback } from './feedback.svelte'

  let {
    /** The exact string the shell derived: handed to the clipboard unchanged. */
    text,
    /** The action's word, drawn as the button's label and its accessible name. */
    label,
  }: { text: string; label: string } = $props()

  /** The pane's language, so the two words follow the app (0.2.0, D4). */
  const words = $derived(copyFeedbackCopy(language.current))
  const feedback = createCopyFeedback()

  const copied = $derived(feedback.state === 'copied')
  const failed = $derived(feedback.state === 'failed')
  /** What the live region says, and nothing while the button says its plain word. */
  const said = $derived(copySaid(feedback.state, words))

  onDestroy(feedback.dispose)
</script>

<button
  class="cf-btn"
  class:cf-copied={copied}
  class:cf-failed={failed}
  type="button"
  aria-label={label}
  onclick={() => void feedback.run(text)}>
  {#if copied}<span class="cf-mark" aria-hidden="true">✓</span> {words.copied}{:else if failed}{words.failed}{:else}{label}{/if}
</button>
<span class="vh" role="status" aria-live="polite">{said}</span>

<style>
  /* The button the phone section draws on both copyable lines: one border, the
     app's own type, and a word that fits whatever state it is in. */
  .cf-btn { flex: none; padding: 3px 10px; border: 1px solid var(--border); border-radius: 6px; background: none; color: var(--muted); font: inherit; font-size: 12px; white-space: nowrap; cursor: pointer; transition: color 120ms ease, border-color 120ms ease; }
  .cf-btn:hover { background: var(--surface2); color: var(--text); }
  /* The two answered states: the copy's own colour, and the refusal's. The
     reduced-motion block at the end of `app.css` turns the transition off. */
  .cf-btn.cf-copied { color: var(--success); border-color: var(--success); }
  .cf-btn.cf-failed { color: var(--danger); border-color: var(--danger); }
  .cf-mark { font-weight: 700; }
</style>

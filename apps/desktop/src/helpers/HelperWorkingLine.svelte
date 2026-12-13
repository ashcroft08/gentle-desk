<script lang="ts">
  // The helper's own working line (S3): the chat's working look - a thin spinner,
  // the word and the seconds it has been working - driven by the HELPER's
  // Running status, with no session-mode control at its edge (that control
  // writes the chat's mode, which is not this helper's to change).
  //
  // It is a helper-only line rather than an extraction of `WorkingLine`'s clock:
  // the chat's rules for `.work-line` live in app.css, which is not this task's
  // to change, so a shared component could only reach the chat's look by adding
  // a second global selector there or by duplicating declarations into it. Own
  // class names keep the chat's row untouched (S4) while drawing the same
  // anatomy, against the same global `tc-spin` keyframes and the same
  // reduced-motion rule that stops every animation.
  //
  // The clock is the WEB's, exactly as the chat's: it counts from the moment this
  // line mounts, which is the moment the helper's status became Running.
  import { language } from '../i18n/language.svelte'
  import { threadCopy } from '../thread/copy'

  /** The line's own word in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))

  /** How long this helper has been working, in whole seconds. */
  let seconds = $state(0)

  // One clock per run: it starts at mount, ticks while the line is drawn, and is
  // thrown away - never left running - when the helper stops running and the
  // line is removed.
  $effect(() => {
    const start = Date.now()
    seconds = 0
    const tick = setInterval(() => {
      seconds = Math.floor((Date.now() - start) / 1000)
    }, 1000)
    return () => clearInterval(tick)
  })
</script>

<p class="ht-work">
  <span class="ht-spin" aria-hidden="true"></span>
  <span class="ht-word">{copy.working}</span>
  <span class="ht-n" aria-hidden="true">{seconds}s</span>
</p>

<style>
  .ht-work {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    padding: 0 4px;
    font-size: 11.5px;
    color: var(--faint);
  }

  .ht-spin {
    width: 9px;
    height: 9px;
    flex: none;
    border: 1.5px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: tc-spin 0.9s linear infinite;
  }

  .ht-word {
    color: var(--muted);
  }

  .ht-n {
    font-variant-numeric: tabular-nums;
  }
</style>

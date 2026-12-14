<script lang="ts">
  // The helper's own working line (S3): the chat's working look - a thin spinner,
  // the word and the agent's time - driven by the HELPER's Running status, with no
  // session-mode control at its edge (that control writes the chat's mode, which
  // is not this helper's to change).
  //
  // It is a helper-only line rather than an extraction of `WorkingLine`'s clock:
  // the chat's rules for `.work-line` live in app.css, which is not this task's
  // to change, so a shared component could only reach the chat's look by adding
  // a second global selector there or by duplicating declarations into it. Own
  // class names keep the chat's row untouched (S4) while drawing the same
  // anatomy, against the same global `tc-spin` keyframes and the same
  // reduced-motion rule that stops every animation.
  //
  // The CLOCK is the agent's, not this line's (status-panel S12): it counts from
  // the child's own `startedAt` - the very moment the panel's card counts from,
  // read through the panel's own `span`/`elapsed` rules - so the thread and the
  // card can never show two numbers for one agent. A helper the child gave no
  // start has no duration at all, and none is invented for it (S10).
  import { language } from '../i18n/language.svelte'
  import { startTicking } from '../panel/clock'
  import { elapsed, span } from '../panel/format'
  import { threadCopy } from '../thread/copy'

  let {
    startedAt = null,
  }: {
    /** The child's own start of this agent, in epoch milliseconds, or `null`. */
    startedAt?: number | null
  } = $props()

  /** The line's own word in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))

  /** The panel's one-clock value, read the same way its cards read it (S12). */
  let now = $state(Date.now())

  /** How long the agent has been working, or `null` while it has no start. */
  const total = $derived(startedAt === null ? null : span(startedAt, null, now))

  // One interval while the line is drawn, thrown away with it: the same tick the
  // panel's labels use, so the two numbers move together.
  $effect(() => {
    if (startedAt === null) return
    now = Date.now()
    return startTicking((at) => {
      now = at
    })
  })
</script>

<p class="ht-work">
  <span class="ht-spin" aria-hidden="true"></span>
  <span class="ht-word">{copy.working}</span>
  {#if total !== null}
    <span class="ht-sep" aria-hidden="true">{'\u00b7'}</span>
    <span class="ht-n" aria-hidden="true">{elapsed(total.ms)}</span>
  {/if}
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

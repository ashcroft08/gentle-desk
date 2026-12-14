<script lang="ts">
  // What the agent was asked (status-panel S12): the task's own prompt, read
  // through the chat's renderer - the same `thread/markdown` cache the thread's
  // said items go through, so a bold line, a list and a link read here exactly as
  // they read in the thread - inside a quiet box that names it.
  //
  // The box holds THREE lines of it and offers the rest: whether the text needs
  // the toggle is the clamped box's own answer (`scrollHeight` against
  // `clientHeight`), never a guess this side makes from the text's length, so a
  // prompt that fits is drawn whole with no toggle at all. The measurement runs
  // while the box is clamped and again whenever the prompt changes; once the
  // reader opened it the box is measured no more, so the way back never folds
  // itself.
  //
  // Nothing here animates: clamping and unfolding are one render each, so there is
  // no motion for `prefers-reduced-motion` to reduce.
  import { language } from '../i18n/language.svelte'
  import Markdown from '../thread/Markdown.svelte'
  import { createMarkdownCache } from '../thread/markdown'
  import { helpersCopy } from './copy'

  let {
    prompt,
    id,
    cut = false,
  }: {
    /** The task's prompt as Rust carries it: the child's own words. */
    prompt: string
    /** The thread the prompt belongs to, keying its one markdown render. */
    id: string
    /**
     * Whether that prompt is NOT the whole request (S12): the child cut it at its
     * own bound, or the push did. The box says so instead of letting the reader
     * read the last word of a cut request as its end.
     */
    cut?: boolean
  } = $props()

  /** The box's own words in the language the app holds (0.2.0, S3, D4). */
  const copy = $derived(helpersCopy(language.current))

  /** The thread's renderer, reused: one cache, one key per prompt. */
  const cache = createMarkdownCache()

  const html = $derived.by(() => cache.htmlFor(`prompt:${id}`, prompt))

  // The cache follows the prompt on screen: another agent's box keeps no render
  // of the prompt this one no longer draws.
  $effect(() => cache.retain([`prompt:${id}`]))

  /** The label's id: one box per thread, so the name is the box's own text. */
  const labelId = $derived(`ht-ask-${id}`)

  /** Whether the text is cut to its three lines, and whether it needs to be. */
  let clamped = $state(true)
  let overflows = $state(false)
  let box = $state<HTMLElement | null>(null)

  $effect(() => {
    const element = box
    if (element === null || !clamped) return
    // A prompt with no words asks nothing, so it never needs the toggle.
    if (prompt.trim() === '') {
      overflows = false
      return
    }
    overflows = element.scrollHeight > element.clientHeight + 1
  })
</script>

<div class="ht-ask" role="group" aria-labelledby={labelId}>
  <p class="ht-ask-lbl" id={labelId}>{copy.promptLabel}</p>
  <!-- Clamped by CSS to three lines: the browser's own line clamp, so no height
       is computed here and a wrapped long line is counted as the lines it takes. -->
  <div class="ht-ask-md" class:clamped bind:this={box}>
    <Markdown {html} />
  </div>
  {#if overflows}
    <button
      type="button"
      class="ht-ask-more"
      aria-expanded={!clamped}
      onclick={() => (clamped = !clamped)}
    >
      {clamped ? copy.showMore : copy.showLess}
    </button>
  {/if}
  {#if cut}
    <!-- The prompt on screen is not all of it: said once, quietly, and whether
         the agent's side cut it or this push did. -->
    <p class="ht-ask-cut">{copy.promptCut}</p>
  {/if}
</div>

<style>
  /* 03-agent-thread.html's `.prompt`: a quiet surface, a hairline, and the label
     above the text (11px/600 faint uppercase, the system's section label). */
  .ht-ask {
    padding: 10px 14px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--surface);
    color: var(--muted);
  }

  .ht-ask-lbl {
    margin: 0 0 4px;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .ht-ask-md {
    font-size: 12px;
    line-height: 1.55;
  }

  /* Three lines and no more, cut by the renderer rather than by a height: the
     toggle below appears only when this really cut something. */
  .ht-ask-md.clamped {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }

  /* The artboard's `.more`: the accent link-word under the box. */
  .ht-ask-more {
    margin-top: 4px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--accent);
    font-size: 12px;
    cursor: pointer;
  }

  .ht-ask-more:hover {
    text-decoration: underline;
  }

  /* The cut note: the faintest line of the box, under the text it belongs to. */
  .ht-ask-cut {
    margin: 4px 0 0;
    color: var(--faint);
    font-size: 11.5px;
  }
</style>

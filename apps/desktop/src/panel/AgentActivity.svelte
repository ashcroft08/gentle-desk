<script lang="ts">
  // The selected agent's live activity inside the Agents modal (gentle-shell-gpui
  // style): the same reasoning rows, tool calls and replies the agent thread draws,
  // rendered as a full-height reading column in the modal's main area.
  import type {
    HelperThreadItemView_Serialize as Item,
    HelperThreadView,
  } from '../contract/bindings'
  import HelperPrompt from '../helpers/HelperPrompt.svelte'
  import HelperThreadItem from '../helpers/HelperThreadItem.svelte'
  import HelperWorkingLine from '../helpers/HelperWorkingLine.svelte'
  import { language } from '../i18n/language.svelte'
  import { createMarkdownCache } from '../thread/markdown'
  import JumpLatest from '../thread/JumpLatest.svelte'
  import { nearBottom, nextScrollTop } from '../thread/scroll'
  import { agentsCopy } from './agents-copy'
  import { helpersCopy } from '../helpers/copy'

  let {
    thread = null,
    startedAt = null,
  }: {
    thread?: HelperThreadView | null
    startedAt?: number | null
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  const helperWords = $derived(helpersCopy(language.current))
  const cache = createMarkdownCache()
  const items = $derived(thread === null ? [] : (thread.items as Item[]))
  const rows = $derived.by(() =>
    items.map((item, index) => ({
      item,
      html:
        item.kind === 'Said' && thread !== null
          ? cache.htmlFor(`${thread.id}:${index}`, item.text)
          : '',
    })),
  )
  $effect(() => {
    if (thread === null) return
    cache.retain(rows.map((_, index) => `${thread.id}:${index}`))
  })

  // The feed scrolls like the chat thread: it follows the bottom while the
  // reader is there (new rows included) and leaves them alone while they read
  // above it, where the jump-to-latest arrow brings them back. The rule is the
  // thread's own (`thread/scroll.ts`), never a second one.
  let feed = $state<HTMLElement | null>(null)
  let stick = $state(true)
  let away = $state(false)

  function onScroll(): void {
    if (feed === null) return
    const atBottom = nearBottom(feed.scrollTop, feed.scrollHeight, feed.clientHeight)
    stick = atBottom
    away = !atBottom
  }

  function jump(): void {
    if (feed === null) return
    feed.scrollTop = Math.max(0, feed.scrollHeight - feed.clientHeight)
    stick = true
    away = false
  }

  // A new row (or the working line) while the reader is at the bottom.
  $effect(() => {
    void rows.length
    void thread?.items.length
    void thread?.status
    if (feed === null || !stick) return
    const target = nextScrollTop(feed, true)
    if (target !== null) feed.scrollTop = target
  })

  // Another thread opens at its own latest row: the away state belongs to the
  // thread the reader was on, never carried over to the next one.
  let shownThread: string | null = null
  $effect(() => {
    const id = thread?.id ?? null
    if (id === shownThread) return
    shownThread = id
    stick = true
    away = false
    if (feed !== null) feed.scrollTop = Math.max(0, feed.scrollHeight - feed.clientHeight)
  })
</script>

<section class="ag-activity full">
  {#if thread === null}
    <div class="ag-activity-empty">
      <span class="ag-spin" aria-hidden="true"></span>
      <span>{copy.activityLoading}</span>
    </div>
  {:else}
    <div class="ag-activity-feed" bind:this={feed} onscroll={onScroll}>
      {#key thread.id}
        <HelperPrompt prompt={thread.prompt} id={thread.id} cut={thread.prompt_cut} />
      {/key}
      {#if thread.dropped > 0}
        <p class="ag-dropped">{helperWords.droppedLine(thread.dropped)}</p>
      {/if}
      {#if rows.length === 0}
        <p class="ag-act-empty">{copy.activityEmpty}</p>
      {/if}
      {#each rows as row, index (index)}
        <HelperThreadItem item={row.item} html={row.html} />
      {/each}
      {#if thread.status === 'Running'}
        <HelperWorkingLine {startedAt} />
      {/if}
    </div>
    {#if away}
      <JumpLatest onpress={jump} />
    {/if}
  {/if}
</section>

<style>
  .ag-activity.full { position: relative; display: flex; flex-direction: column; min-height: 0; flex: 1 1 0; }
  .ag-activity-feed { flex: 1 1 0; min-height: 0; overflow-y: auto; padding: 2px 6px 12px 0; display: flex; flex-direction: column; gap: 10px; }
  /* A tool card has `overflow: hidden`, so its flex minimum height is 0: without
     this the feed shrinks every card to a couple of pixels (only its borders)
     instead of scrolling. */
  .ag-activity-feed > :global(*) { flex: none; }
  .ag-activity-empty { display: inline-flex; align-items: center; gap: 8px; color: var(--muted); font-size: 12px; padding: 8px 2px; }
  .ag-spin { width: 12px; height: 12px; border-radius: 999px; border: 2px solid var(--border); border-top-color: var(--accent); animation: ag-spin 0.9s linear infinite; }
  @keyframes ag-spin { to { transform: rotate(360deg); } }
  @media (prefers-reduced-motion: reduce) { .ag-spin { animation: none; } }
  .ag-dropped { margin: 0; color: var(--faint); font-size: 11.5px; padding: 4px 2px; }
  .ag-act-empty { margin: 0; color: var(--faint); font-size: 12px; padding: 6px 2px; }
</style>

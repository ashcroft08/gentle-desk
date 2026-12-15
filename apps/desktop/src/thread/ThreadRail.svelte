<script lang="ts" module>
  // One id per rail drawn, so `aria-describedby` names a node no other one claims.
  let next = 0
</script>

<script lang="ts">
  // The rail of the messages the user sent (thread-navigation T3, S2-S5): ONE
  // tick per index entry, in the session's own scale - so the messages the tail
  // does not dare draw still get their place - with the ticks of the ones on
  // screen emphasised, the latest one marked, and a tooltip that opens on hover
  // AND on focus and is the tick's accessible description.
  //
  // It is ONE tab stop: the ticks share one place in the tab order and the arrows
  // walk them, which is why no tick is reachable by Tab on its own. The jump is
  // not decided here - the thread knows which rows it has drawn - so this
  // component only names the entry that was asked for.
  //
  // The POINTER is the lane's, not one tick's: ticks can sit 3 px apart, so their
  // 10 px targets overlap and whichever target drew last would otherwise answer.
  // The lane asks `nearestTick` by y instead, for the bubble and for the jump
  // alike - the keyboard is untouched, one tab stop walked by the arrows.
  //
  // Its class names are its own (`thread-rail`, `rail-tick`), never one of
  // app.css's, and every value is a theme.css token; the bubble is its own small
  // component (`RailTip`) for the same reason.
  import type { UserIndexEntryView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { threadCopy } from './copy'
  import RailTip from './RailTip.svelte'
  import { TICK_H, inBand, nearestTick, tickTops, type Band } from './rail-geometry'
  import { createRailSource } from './rail-source'

  let {
    entries,
    rows,
    revision = undefined,
    height = 0,
    band = null,
    pending = null,
    onjump,
    onwheel,
  }: {
    /** Every message the user sent in this chat's session, oldest first (S2). */
    entries: UserIndexEntryView[]
    /** How many rows the session holds: the scale the ticks are placed in. */
    rows: number
    /** The index revision (chat + revision): the rail is redrawn only when it moves (S7). */
    revision?: number | string
    /** The lane's height in px, measured by the thread (`tickTops`' own span). */
    height?: number
    /** The rows the reader has on screen, or `null` while none is a user message. */
    band?: Band | null
    /** The message whose history is on its way, drawn in the warning tint. */
    pending?: string | null
    /** The message the user asked for. */
    onjump: (entry: UserIndexEntryView) => void
    /** The wheel over the lane belongs to the thread, never to this box. */
    onwheel?: (delta: number) => void
  } = $props()

  /** The rail's words in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))

  /** The index snapshot drawn now, kept while its revision does not move. */
  const railSource = createRailSource()
  const source = $derived.by(() => railSource(entries, rows, revision))

  /** Where each tick sits: its own share of the session, nudged only by MIN_SEP. */
  const tops = $derived(tickTops(source.entries.map((entry) => entry.row), source.rows, height))

  /** The tick the arrows walk, and the one that holds the rail's tab stop. */
  let active = $state(-1)

  /** The one bubble: what the tick under the pointer or the focus says. */
  let tip = $state<{ text: string; top: number } | null>(null)

  /** The ticks themselves, so a keyboard step can move the focus with it. */
  let nodes: (HTMLButtonElement | undefined)[] = $state([])

  /** The bubble's id, unique for this rail. */
  const tipId = `thread-rail-tip-${next++}`

  // A new message adds a tick at the end, and the tab stop starts on the latest:
  // it never points past the list, and never outside it.
  $effect(() => {
    const last = source.entries.length - 1
    if (active < 0 || active > last) active = last
  })

  /** Shows the entry's first line beside its tick, inside the lane's own span. */
  function showTip(index: number): void {
    const entry = source.entries[index]
    if (entry === undefined) return
    const middle = (tops[index] ?? 0) + Math.round(TICK_H / 2)
    const top = Math.min(Math.max(middle, 30), Math.max(30, height - 30))
    tip = { text: entry.first_line, top }
  }

  /** One keyboard step of the rail: arrows and ends move, Enter and Space jump. */
  function step(event: KeyboardEvent, index: number): void {
    const last = source.entries.length - 1
    let next: number | null = null
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') next = Math.min(index + 1, last)
    else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') next = Math.max(index - 1, 0)
    else if (event.key === 'Home') next = 0
    else if (event.key === 'End') next = last
    else if (event.key === 'Escape') {
      ;(document.activeElement as HTMLElement | null)?.blur()
      return
    } else if (event.key === 'Enter' || event.key === ' ') {
      // The tick is a button, so its own activation is cancelled here: the jump
      // happens once, on the key, whatever the browser would do next.
      event.preventDefault()
      onjump(source.entries[index])
      return
    }
    if (next === null) return
    event.preventDefault()
    active = next
    // The tick is inside the lane the thread already positioned: the focus must
    // not scroll anything to reach it, the window's frame included.
    nodes[next]?.focus({ preventScroll: true })
  }

  /** The wheel over the lane scrolls the thread: 18 px of edge are not a wall. */
  function forward(event: WheelEvent): void {
    if (onwheel === undefined || event.deltaMode !== 0) return
    onwheel(event.deltaY)
    event.preventDefault()
  }

  /** The tick a pointer event names: the lane's own y, resolved by geometry (S4). */
  function at(event: MouseEvent): number {
    const lane = event.currentTarget as HTMLElement
    return nearestTick(tops, event.clientY - lane.getBoundingClientRect().top)
  }
</script>

<!-- The lane is ONE pointer target, not a control: the ticks inside it are the
     buttons, and they are the keyboard's (one tab stop, arrows walking them,
     S5). A key handler here would be a second, duplicate way to jump. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav
  class="thread-rail"
  aria-label={copy.railLabel}
  onwheel={forward}
  onmousemove={(event) => showTip(at(event))}
  onmouseleave={() => (tip = null)}
  onclick={(event) => {
    const entry = source.entries[at(event)]
    if (entry !== undefined) onjump(entry)
  }}
>
  {#each source.entries as entry, index (entry.id)}
    <button
      class="rail-tick"
      class:in-band={inBand(entry.row, band)}
      class:is-last={index === source.entries.length - 1}
      class:is-waiting={entry.id === pending}
      type="button"
      tabindex={index === active ? 0 : -1}
      style:top="{tops[index] ?? 0}px"
      aria-label={copy.railTick(index + 1, source.entries.length)}
      aria-describedby={tipId}
      bind:this={nodes[index]}
      onclick={(event) => {
        // A real press lands on the lane (the targets take no pointer), so this is
        // the keyboard's and an assistant's activation: one jump, never two.
        event.stopPropagation()
        onjump(entry)
      }}
      onmouseenter={() => showTip(index)}
      onmouseleave={() => (tip = null)}
      onfocus={() => showTip(index)}
      onblur={() => (tip = null)}
      onkeydown={(event) => step(event, index)}
    >
      <i></i>
    </button>
  {/each}
  <RailTip {tipId} {tip} />
</nav>

<style>
  /* The lane the thread positions: no background and no second scrollbar, only
     the marks. It takes the pointer for the whole 18 x 1 column - that is how the
     nearest tick answers - and the wheel is still handed to the thread. */
  .thread-rail {
    position: relative;
    width: 100%;
    height: 100%;
    z-index: 5;
    cursor: pointer;
    pointer-events: auto;
  }

  /* A tick: 10 px tall for the keyboard's focus ring, the bar inside 2 px,
     right-aligned so it grows away from the scrollbar and never towards a
     bubble's corner. It takes no pointer events of its own: 3 px apart, its
     10 px box would bury the neighbours - the lane resolves the nearest one. */
  .rail-tick {
    position: absolute;
    right: 0;
    width: 18px;
    height: 10px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0;
    border: 0;
    background: transparent;
    border-radius: 3px;
    cursor: pointer;
    pointer-events: none;
  }

  .rail-tick i {
    display: block;
    width: 10px;
    height: 2px;
    border-radius: 999px;
    background: var(--faint);
    transition:
      width 120ms ease,
      background-color 120ms ease;
  }

  .rail-tick.in-band i {
    width: 14px;
    background: var(--text);
  }


  .rail-tick.is-last i {
    width: 16px;
    height: 3px;
    background: var(--accent);
  }

  .rail-tick:hover i {
    width: 18px;
    background: var(--text);
  }

  /* The waiting tick: the only amber of the design, and it says "in progress". */
  .rail-tick.is-waiting i {
    width: 18px;
    background: var(--warning);
  }

  /* The house's rail focus: an accent ring against the tick plus the tint band. */
  .rail-tick:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 0;
    background: var(--tint);
  }

  .rail-tick:focus-visible i {
    width: 18px;
    background: var(--text);
  }

  .rail-tick.is-last:hover i,
  .rail-tick.is-last:focus-visible i {
    background: var(--accent);
  }

  @media (prefers-reduced-motion: reduce) {
    .rail-tick i {
      transition: none;
    }
  }
</style>

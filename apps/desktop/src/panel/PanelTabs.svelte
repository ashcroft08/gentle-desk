<script lang="ts">
  // The status panel's tablist (status-panel S1, S13): the five sections, each one
  // an icon and - only when there is something to count - the count in a quiet
  // pill BESIDE its word, the open one underlined in the accent colour. It is the
  // chat header's switch in the other column - one tab stop, the arrow keys walk -
  // and it reports the section the user asked for; the panel below owns which one
  // that is.
  import { untrack } from 'svelte'
  import type {
    HelpersView_Serialize as Helpers,
    PanelView_Serialize as PanelView,
  } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { needsFold } from './fold'
  import { tabPill } from './format'
  import { PANEL_BODY_IDS, PANEL_TABS, PANEL_TAB_ICONS, PANEL_TAB_IDS, panelTabAfter, type PanelTab } from './tabs'

  let {
    tab,
    panel = null,
    helpers = null,
    onSelect,
  }: {
    /** The section that is open, as the panel keeps it. */
    tab: PanelTab
    /** The four sections the child answered, for the counts. */
    panel?: PanelView | null
    /** The foreground chat's helpers, for the Agents count. */
    helpers?: Helpers | null
    /** The section the user asked for, by click or by key. */
    onSelect: (tab: PanelTab) => void
  } = $props()

  /** The tablist's words in the language the app holds (0.2.0, S3, D4). */
  const copy = $derived(panelCopy(language.current))

  /** The class the row carries while its labels no longer fit (S13). */
  const FOLDED = 'sp-folded'

  /** The row itself, which is the box that gets measured (S13). */
  let row = $state<HTMLElement | null>(null)

  /** Whether the row is drawn as icon + count, with the label in a bubble (S13). */
  let folded = $state(false)

  /** The pill each tab draws, so a count appearing measures the row again (S13). */
  const pills = $derived(PANEL_TABS.map((item) => tabPill(item, panel, helpers)))

  /**
   * Ask the browser whether the row still fits (S13).
   *
   * A folded row is narrower than its own labels, so measuring it as drawn could
   * never answer this: the full form is restored first, `scrollWidth` and
   * `clientWidth` are read, and the answer is written back. The removal and the
   * reads happen in this one task, so no frame is painted in between. The width a
   * font-metric table would give is never the switch - it is measured narrower
   * than the window draws, which is how the shipped row clipped while a threshold
   * said it fit (the artboard's notes 3-4).
   */
  function measure(): void {
    const element = row
    if (element === null) return
    element.classList.remove(FOLDED)
    const content = element.scrollWidth
    const box = element.clientWidth
    // The answer the row already gives is read untracked: it decides which side of
    // the hysteresis band applies, and it must not make this measurement re-run.
    const answer = needsFold(content, box, untrack(() => folded))
    folded = answer
    // The template carries this class as its state, but a state that did not
    // change never re-renders - and this function removed the class to measure -
    // so the answer measured above is written back here as well.
    element.classList.toggle(FOLDED, answer)
  }

  $effect(() => {
    // The pills and the words are read so a count that appears, a count that stops
    // being drawn or a language switch (which resizes every label) measures the
    // row again: what changed is the content, not the row's own box.
    void pills
    void copy
    measure()
  })

  $effect(() => {
    const element = row
    if (element === null || typeof ResizeObserver !== 'function') return
    const observer = new ResizeObserver(() => measure())
    observer.observe(element)
    return () => observer.disconnect()
  })

  $effect(() => {
    // The reader's typography (Settings > Appearance) is painted on the PAGE, not
    // on the row: a wider family grows the labels while the row's box stays the
    // same, so its own size never changes and only the page's style can say so.
    if (typeof MutationObserver !== 'function') return
    const observer = new MutationObserver(() => measure())
    for (const painted of [document.documentElement, document.body]) {
      observer.observe(painted, { attributes: true, attributeFilter: ['style'] })
    }
    return () => observer.disconnect()
  })

  $effect(() => {
    // A family that arrives after the first paint is wider than the fallback the
    // row was measured with, so the fonts' own readiness measures it again.
    const fonts = document.fonts
    if (fonts === undefined || typeof fonts.ready?.then !== 'function') return
    let live = true
    fonts.ready.then(
      () => {
        if (live) measure()
      },
      () => {},
    )
    return () => {
      live = false
    }
  })

  /** A key that walks the sections also takes the focus with it. */
  function keyed(event: KeyboardEvent, from: PanelTab): void {
    const next = panelTabAfter(event.key, from)
    if (next === null) return
    event.preventDefault()
    onSelect(next)
    document.getElementById(PANEL_TAB_IDS[next])?.focus()
  }
</script>

<div class="sp-tabs" role="tablist" aria-label={copy.tabsLabel} bind:this={row} class:sp-folded={folded}>
  {#each PANEL_TABS as item (item)}
    {@const count = tabPill(item, panel, helpers)}
    <button
      type="button"
      role="tab"
      id={PANEL_TAB_IDS[item]}
      aria-controls={PANEL_BODY_IDS[item]}
      aria-selected={tab === item}
      tabindex={tab === item ? 0 : -1}
      aria-label={copy.tabName(item, count)}
      onclick={() => onSelect(item)}
      onkeydown={(event) => keyed(event, item)}
    >
      <Icon name={PANEL_TAB_ICONS[item]} size={16} />
      <!-- The section's word and its count on one line (S13): beside, never below,
           so the row reads «Changes 2 · Tasks 0/3 · Agents 1 · Jobs · Review».
           The count is drawn ONLY when there is something to count: no pill and no
           gap for a dash or a zero, so the words carry the row alone. -->
      <span class="sp-tab-line">
        <span class="sp-tab-label">{copy.tabs[item]}</span>
        {#if count.kind === 'value' || count.kind === 'fraction'}
          <span class="sp-tab-count" class:sp-tab-count-on={tab === item}>{count.text}</span>
        {/if}
      </span>
      <!-- The label's bubble, drawn only while the row is folded. It is a courtesy
           for the eye: the name above already carries the word and the count. -->
      <span class="sp-tab-tip" aria-hidden="true">{copy.tabs[item]}</span>
    </button>
  {/each}
</div>

<style>
  /* 01-panel.html's `.ptabs` and `.ptab`: the row of five, the open one carrying
     the accent on its word, its count and the underline under them. Since the
     maintainer asked for the two top bars to line up (S11 follow-up), the row
     takes the SAME height token the chat header takes: one height, stated once,
     so both bottom borders are the same line - and the tabs' own content centres
     in it instead of deciding it.

     No overflow is stated: what does not fit must stay visible to `scrollWidth`,
     which is the one number the fold is decided by (S13), and the folded row's
     bubble must not be clipped. */
  .sp-tabs {
    display: flex;
    flex: none;
    height: var(--chrome-row-h);
    padding: 0 4px;
    border-bottom: 1px solid var(--border);
  }

  .sp-tabs button {
    /* The anchor of the label's bubble, which hangs under the cell (S13). */
    position: relative;
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    /* No vertical padding: the row's shared height places the icon, the word and
       the count, and the 2px underline is the tab's own last 2px - on the line. */
    padding: 0 2px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    transition:
      color 120ms ease,
      background 120ms ease,
      border-color 120ms ease;
  }

  .sp-tabs button:hover {
    color: var(--text);
    background: var(--surface2);
  }

  .sp-tabs button[aria-selected='true'] {
    color: var(--accent);
    border-bottom-color: var(--accent);
    background: color-mix(in srgb, var(--tint) 70%, transparent);
  }

  /* Focus lands INSIDE the cell: the app's ring is 2px at +2, which in a 52px row
     would cross the row's bottom border and the neighbouring cell. */
  .sp-tabs button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    border-radius: 6px;
  }

  /* The word and its count on ONE line: beside, never below (S13). */
  .sp-tab-line {
    display: inline-flex;
    align-items: center;
    gap: 3px;
  }

  .sp-tab-label {
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
  }
</style>

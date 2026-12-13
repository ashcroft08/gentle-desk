<script lang="ts">
  // The status panel's tablist (status-panel S1): the five sections, each one an
  // icon and its count, the open one underlined in the accent colour. It is the
  // chat header's switch in the other column - one tab stop, the arrow keys walk
  // - and it reports the section the user asked for; the panel below owns which
  // one that is.
  import type {
    HelpersView_Serialize as Helpers,
    PanelView_Serialize as PanelView,
  } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { tabCount } from './format'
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

  /** A key that walks the sections also takes the focus with it. */
  function keyed(event: KeyboardEvent, from: PanelTab): void {
    const next = panelTabAfter(event.key, from)
    if (next === null) return
    event.preventDefault()
    onSelect(next)
    document.getElementById(PANEL_TAB_IDS[next])?.focus()
  }
</script>

<div class="sp-tabs" role="tablist" aria-label={copy.tabsLabel}>
  {#each PANEL_TABS as item (item)}
    <button
      type="button"
      role="tab"
      id={PANEL_TAB_IDS[item]}
      aria-controls={PANEL_BODY_IDS[item]}
      aria-selected={tab === item}
      tabindex={tab === item ? 0 : -1}
      onclick={() => onSelect(item)}
      onkeydown={(event) => keyed(event, item)}
    >
      <Icon name={PANEL_TAB_ICONS[item]} size={16} />
      <!-- The section's word and its count on one line, so a reader hears
           "Changes 2" and the count is never a number read off a picture. -->
      <span class="sp-tab-label">{copy.tabs[item]} <span class="sp-tab-count">{tabCount(item, panel, helpers)}</span></span>
    </button>
  {/each}
</div>

<style>
  /* 01-panel.html's `.ptabs` and `.ptab`: the row of five, the open one carrying
     the accent on its word, its count and the underline under them. Since the
     maintainer asked for the two top bars to line up (S11 follow-up), the row
     takes the SAME height token the chat header takes: one height, stated once,
     so both bottom borders are the same line - and the tabs' own content centres
     in it instead of deciding it. */
  .sp-tabs {
    display: flex;
    flex: none;
    height: var(--chrome-row-h);
    padding: 0 4px;
    border-bottom: 1px solid var(--border);
  }

  .sp-tabs button {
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
      border-color 120ms ease;
  }

  .sp-tabs button:hover {
    color: var(--text);
    background: var(--surface2);
  }

  .sp-tabs button[aria-selected='true'] {
    color: var(--accent);
    border-bottom-color: var(--accent);
  }

  .sp-tab-label {
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
  }

  .sp-tab-count {
    color: var(--faint);
    font-size: 10.5px;
    font-variant-numeric: tabular-nums;
  }

  .sp-tabs button[aria-selected='true'] .sp-tab-count {
    color: var(--accent);
  }
</style>

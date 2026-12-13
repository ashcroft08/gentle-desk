<script lang="ts">
  // The panel's Agentes section (status-panel S2): the chat's own helpers as cards,
  // one per agent, drawn from the EXISTING helpers state - no second read, no second
  // intent. A running agent wears the spinning ring, a done one the check, a failed
  // one the cross, and that mark carries the child's status word as its accessible
  // name: since S12 the card's meta line does not repeat it (the spinner says it),
  // so the state is still TEXT and never only a shape.
  //
  // The whole card is the button (L2: the "Abrir hilo" label is unnecessary), and
  // since S12 it TOGGLES: a click on the closed agent's card walks the path the
  // panel already has - `SelectHelper`, which the reducer answers by opening that
  // helper's thread - and a click on the OPEN one - the pressed card - sends iced's
  // `CloseHelper`, the same way back the removed back arrow used to send. Either
  // way the shell is asked to show the chat, which is where the thread is drawn.
  import { dispatchIntent } from '../bridge'
  import type {
    HelperRowView_Serialize as HelperRow,
    HelperStatusView,
    HelpersView_Serialize as Helpers,
    PanelAgentClockView_Serialize as AgentClock,
  } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import type { IconName } from '../icons/shapes'
  import { language } from '../i18n/language.svelte'
  import { DOT, panelCopy } from './copy'
  import { elapsed, noteOf, span } from './format'

  let {
    helpers = null,
    clocks = null,
    now = 0,
    selected = null,
    onShowChat = () => {},
  }: {
    /** The foreground chat's helpers, as the Agents tab draws them. */
    helpers?: Helpers | null
    /** The child's own start and end time per agent, keyed by the card's id (S10). */
    clocks?: AgentClock[] | null
    /** The panel's one clock (S10): the moment every running card is drawn at. */
    now?: number
    /** The helper whose thread is open, so its own card stays pressed (S12). */
    selected?: string | null
    /** The shell's switch to the chat, where a thread is drawn (S2, S12). */
    onShowChat?: () => void
  } = $props()

  const copy = $derived(panelCopy(language.current))
  const cards = $derived(helpers?.tasks ?? [])

  /** The glyph a finished agent wears; the running one draws the ring instead. */
  function glyph(status: HelperStatusView): IconName {
    if (status === 'Done') return 'check'
    if (status === 'Failed' || status === 'Cancelled') return 'x'
    return 'clock'
  }

  /**
   * The card's own clock (S10, S12), as the TIME alone: while the agent runs, how
   * long it has run - drawn at the panel's shared clock, so it ticks; once it
   * ended, its total. The spinner, the check or the cross already says which of
   * the two it is, so no «corre ·»/«terminó ·» prefixes it. `null` for a card the
   * child gave no clock (a queued agent), so no time is invented for it.
   */
  function timeOf(row: HelperRow): string | null {
    const clock = clocks?.find((entry) => entry.id === row.id)
    if (clock === undefined) return null
    const at = span(clock.started_at ?? null, clock.ended_at ?? null, now)
    if (at === null) return null
    return elapsed(at.ms)
  }

  /**
   * The card's meta line: the counts the child sent, then its clock when it has
   * one (S10). The status word is NOT in it since S12: the mark beside the name
   * already says it.
   */
  function metaOf(row: HelperRow): string {
    const counts = copy.agentMeta(row.turns, row.tool_calls)
    const time = timeOf(row)
    return time === null ? counts : `${counts} ${DOT} ${time}`
  }

  /**
   * The card's one note line (S12): the desk's own stop in the app's words, else a
   * bare cancel in its word, else the child's own failure exactly as written, else
   * the last real step it ran - and NOTHING when it has none of them. The task's
   * title is the thread's headline, not a step, so it is no fallback here.
   */
  function noteOfRow(row: HelperRow): string | null {
    const note = noteOf(row.error)
    if (note === null) return row.last_step
    if (note.kind === 'stopped') return copy.agentStopped
    if (note.kind === 'cancelled') return copy.agentCancelled
    return note.text
  }

  /**
   * Toggles that agent's thread: the existing selection opens it, and a second
   * click on the pressed card goes back to the chat with iced's CloseHelper
   * (S12). No new intent is invented for either direction.
   */
  function toggle(row: HelperRow): void {
    if (row.id === selected) {
      void dispatchIntent({ type: 'CloseHelper' })
    } else {
      void dispatchIntent({ type: 'SelectHelper', data: { helper_id: row.id } })
    }
    onShowChat()
  }
</script>

{#if cards.length === 0}
  <p class="sp-empty">{copy.empty.agents}</p>
{:else}
  <p class="sp-sum">{copy.agentsSummary(cards.length, helpers?.running ?? 0)}</p>
  {#each cards as row (row.id)}
    {@const note = noteOfRow(row)}
    <button
      type="button"
      class="sp-agent"
      data-agent-id={row.id}
      aria-pressed={row.id === selected}
      onclick={() => toggle(row)}
    >
      <span class="sp-agent-top">
        <!-- The state is the mark's own accessible name: with the word gone from
             the meta line (S12) it is still text, never only a shape. -->
        {#if row.status === 'Running'}
          <span class="sp-ring" role="img" aria-label={row.status_label}></span>
        {:else}
          <span class="sp-mark" role="img" aria-label={row.status_label}>
            <Icon name={glyph(row.status)} size={14} />
          </span>
        {/if}
        <span class="sp-agent-name">{row.agent}</span>
      </span>
      <span class="sp-agent-meta">{metaOf(row)}</span>
      {#if note !== null}
        <span class="sp-agent-snip">{note}</span>
      {/if}
    </button>
  {/each}
{/if}

<style>
  /* 01-panel.html's `.sum` and `.agent`: the line above the cards and one card per
     agent, the whole card a button that lights its border on hover. */
  .sp-sum,
  .sp-empty {
    margin: 2px 4px 10px;
    color: var(--faint);
    font-size: 12px;
  }

  .sp-empty {
    padding: 10px 4px;
  }

  .sp-agent {
    display: block;
    width: 100%;
    margin-bottom: 10px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface2);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition:
      border-color 120ms ease,
      background-color 120ms ease;
  }

  .sp-agent:hover {
    border-color: var(--accent);
  }

  /* 03-agent-thread.html's pressed card (S12): the accent border, the tinted
     surface and the 3px stripe down its left edge mark the agent whose thread is
     the view - the card IS the switch, so it shows where the reader is. */
  .sp-agent[aria-pressed='true'] {
    border-color: var(--accent);
    background: var(--tint);
    box-shadow: inset 3px 0 0 var(--accent);
  }

  .sp-agent-top {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  /* The mark's own box, so the name starts at the same place whether the mark is
     the running ring or a glyph. */
  .sp-mark {
    display: inline-grid;
    place-items: center;
    flex: none;
  }

  .sp-agent-name {
    flex: 1;
    min-width: 0;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* A running agent's ring: the accent circle with one gap, turning in place. */
  .sp-ring {
    flex: none;
    width: 14px;
    height: 14px;
    border: 2px solid var(--accent);
    border-top-color: transparent;
    border-radius: 50%;
    animation: sp-spin 900ms linear infinite;
  }

  @keyframes sp-spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* A reader who asked for less motion keeps the ring and loses the turn. */
  @media (prefers-reduced-motion: reduce) {
    .sp-ring {
      animation: none;
    }
  }

  .sp-agent-meta,
  .sp-agent-snip {
    display: block;
    color: var(--faint);
    font-size: 11.5px;
    margin-top: 4px;
  }

  /* The card's one note (S12): the step it is on, or why it stopped, cut by CSS
     after two lines. A card with neither draws NO line at all. */
  .sp-agent-snip {
    display: -webkit-box;
    margin-top: 6px;
    color: var(--muted);
    font-size: 12px;
    overflow: hidden;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
  }
</style>

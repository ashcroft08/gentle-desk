<script lang="ts">
  // The panel's Agentes section (status-panel S2): the chat's own helpers as cards,
  // one per agent, drawn from the EXISTING helpers state - no second read, no second
  // intent. A running agent wears the spinning ring, a done one the check, a failed
  // one the cross; the status word the child sent is drawn beside them, so the
  // shape is never the only signal.
  //
  // The whole card is the button (L2: the "Abrir hilo" label is unnecessary). Its
  // click walks the path the Agents tab already has - `SelectHelper`, which the
  // reducer answers by opening that helper's thread - and then asks the shell to
  // draw the thread where the chat is shown.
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
  import { elapsed, span } from './format'

  let {
    helpers = null,
    clocks = null,
    now = 0,
    onOpenThread = () => {},
  }: {
    /** The foreground chat's helpers, as the Agents tab draws them. */
    helpers?: Helpers | null
    /** The child's own start and end time per agent, keyed by the card's id (S10). */
    clocks?: AgentClock[] | null
    /** The panel's one clock (S10): the moment every running card is drawn at. */
    now?: number
    /** The shell's switch to the view where the thread is shown (S2). */
    onOpenThread?: () => void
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
   * The card's own clock (S10), in the words the panel uses: while the agent runs,
   * how long it has run - drawn at the panel's shared clock, so it ticks; once it
   * ended, its total. `null` for a card the child gave no clock (a queued agent),
   * so no time is invented for it.
   */
  function timeOf(row: HelperRow): string | null {
    const clock = clocks?.find((entry) => entry.id === row.id)
    if (clock === undefined) return null
    const at = span(clock.started_at ?? null, clock.ended_at ?? null, now)
    if (at === null) return null
    return at.running ? copy.agentRunning(elapsed(at.ms)) : copy.agentEnded(elapsed(at.ms))
  }

  /** The card's meta line: the counts the child sent, then its clock when it has one (S10). */
  function metaOf(row: HelperRow): string {
    const counts = copy.agentMeta(row.status_label, row.turns, row.tool_calls)
    const time = timeOf(row)
    return time === null ? counts : `${counts} ${DOT} ${time}`
  }

  /** Opens that agent's thread: the existing selection, then the chat's view. */
  function open(row: HelperRow): void {
    void dispatchIntent({ type: 'SelectHelper', data: { helper_id: row.id } })
    onOpenThread()
  }
</script>

{#if cards.length === 0}
  <p class="sp-empty">{copy.empty.agents}</p>
{:else}
  <p class="sp-sum">{copy.agentsSummary(cards.length, helpers?.running ?? 0)}</p>
  {#each cards as row (row.id)}
    <button type="button" class="sp-agent" data-agent-id={row.id} onclick={() => open(row)}>
      <span class="sp-agent-top">
        {#if row.status === 'Running'}
          <span class="sp-ring" aria-hidden="true"></span>
        {:else}
          <Icon name={glyph(row.status)} size={14} />
        {/if}
        <span class="sp-agent-name">{row.agent}</span>
      </span>
      <span class="sp-agent-meta">{metaOf(row)}</span>
      <span class="sp-agent-snip">{row.error ?? row.last_step ?? row.title}</span>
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
    transition: border-color 120ms ease;
  }

  .sp-agent:hover {
    border-color: var(--accent);
  }

  .sp-agent-top {
    display: flex;
    align-items: center;
    gap: 8px;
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

  /* The artboard's two-line summary: the step it is on, its failure, else the
     task it was given, cut by CSS after two lines. */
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

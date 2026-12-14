<script lang="ts">
  // One of a chat's agents, as the artboard's card (phone-access S5, screen C):
  // the name, the counts and the clock the child itself reported, and the step it
  // is on - the panel's own lines (`panel/format.ts`, `panel/copy.ts`), not a
  // phone wording of them.
  //
  // The mark is the panel's own rule (`panel/AgentsTab.svelte`): a running agent
  // wears the spinning ring, a done one the check, a failed one the cross - and
  // the status word the child sent is the mark's accessible name, so the shape is
  // never the only signal. The meta line carries the counts and the time ALONE
  // (status-panel S12): the mark already says which state it is. The whole card is
  // the button: it opens the agent's thread.
  import type { PhoneAgentView_Serialize as Agent } from '../../../src/phone/contract'
  import type { LanguageView } from '../../../src/phone/contract'
  import Icon from '../../../src/icons/Icon.svelte'
  import type { IconName } from '../../../src/icons/shapes'
  import { agentMeta, agentNote } from '../format'

  let {
    agent,
    now,
    language,
    onOpen,
  }: {
    agent: Agent
    /** The one clock the screen draws every running card at. */
    now: number
    language: LanguageView
    onOpen: (agent: Agent) => void
  } = $props()

  /** The glyph a finished agent wears; the running one draws the ring instead. */
  const glyph = $derived<IconName>(
    agent.status === 'Done' ? 'check' : agent.status === 'Failed' || agent.status === 'Cancelled' ? 'x' : 'clock',
  )
  /**
   * The card's one note line (S12): the desk's stop or a bare cancel in the app's
   * words, else the child's own failure, else the step the child derived - and
   * `null` when it has none, so a card with no real step draws no second line.
   */
  const note = $derived(agentNote(agent, language))
</script>

<button class="pwa-card" type="button" data-agent-id={agent.id} onclick={() => onOpen(agent)}>
  <span class="pwa-card-top">
    {#if agent.status === 'Running'}
      <span class="pwa-spin" role="img" aria-label={agent.status_label}></span>
    {:else}
      <span class="pwa-mark" role="img" aria-label={agent.status_label}>
        <Icon name={glyph} size={14} />
      </span>
    {/if}
    <span class="pwa-nm">{agent.agent}</span>
  </span>
  <span class="pwa-meta">{agentMeta(agent, now, language)}</span>
  {#if note !== null}
    <span class="pwa-step">{note}</span>
  {/if}
</button>

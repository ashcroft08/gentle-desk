<script lang="ts">
  // One of a chat's agents, as the artboard's card (phone-access S5, screen C):
  // the name, the counts and the clock the child itself reported, and the step it
  // is on.
  //
  // The mark is the panel's own rule (`panel/AgentsTab.svelte`): a running agent
  // wears the spinning ring, a done one the check, a failed one the cross - and
  // the status word the child sent travels in the meta line, so the shape is never
  // the only signal. The whole card is the button: it opens the agent's thread.
  import type { PhoneAgentView_Serialize as Agent } from '../../../src/phone/contract'
  import type { LanguageView } from '../../../src/phone/contract'
  import Icon from '../../../src/icons/Icon.svelte'
  import type { IconName } from '../../../src/icons/shapes'
  import { agentMeta } from '../format'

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
  /** The step it is on or was last on, and its failure if it has one. */
  const step = $derived(agent.error ?? agent.last_step ?? null)
</script>

<button class="pwa-card" type="button" data-agent-id={agent.id} onclick={() => onOpen(agent)}>
  <span class="pwa-card-top">
    {#if agent.status === 'Running'}
      <span class="pwa-spin" aria-hidden="true"></span>
    {:else}
      <Icon name={glyph} size={14} />
    {/if}
    <span class="pwa-nm">{agent.agent}</span>
  </span>
  <span class="pwa-meta">{agentMeta(agent, now, language)}</span>
  {#if step !== null}
    <span class="pwa-step">{step}</span>
  {/if}
</button>

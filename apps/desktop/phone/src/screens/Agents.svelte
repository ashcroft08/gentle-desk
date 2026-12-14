<script lang="ts">
  // A chat's agents (phone-access S5, artboard screen C): the panel's counters
  // line, then the cards in two groups - En marcha / Terminados.
  //
  // The grouping is `agents.agentGroups`, the counters line is the panel's own
  // words (`panel/copy.ts`), and each card is `AgentCard.svelte`. Tapping one
  // opens that agent's thread, one level down.
  import type {
    LanguageView,
    PhoneAgentView_Serialize as Agent,
    PhoneAgentsView_Serialize as Agents,
  } from '../../../src/phone/contract'
  import { agentGroups } from '../agents'
  import { agentsSummary } from '../format'
  import type { PhoneCopy } from '../copy'
  import AgentCard from './AgentCard.svelte'

  let {
    agents,
    now,
    language,
    copy,
    onOpen,
  }: {
    agents: Agents
    now: number
    language: LanguageView
    copy: PhoneCopy
    onOpen: (agent: Agent) => void
  } = $props()

  const cards = $derived(agentGroups(agents.rows))
  /** The two headings, in the artboard's order. */
  const TITLES = { running: 'agentsRunning', finished: 'agentsFinished' } as const
</script>

{#if agents.rows.length === 0}
  <p class="pwa-empty">{copy.emptyAgents}</p>
{:else}
  <div class="pwa-list">
    <p class="pwa-sub">{agentsSummary(agents.total, agents.running, language)}</p>
    {#each cards as card (card.key)}
      <h2 class="pwa-group">{copy[TITLES[card.key]]}</h2>
      {#each card.agents as agent (agent.id)}
        <AgentCard {agent} {now} {language} {onOpen} />
      {/each}
    {/each}
    {#if agents.rows.length < agents.total}
      <p class="pwa-empty">{copy.moreAgents(agents.total - agents.rows.length)}</p>
    {/if}
  </div>
{/if}

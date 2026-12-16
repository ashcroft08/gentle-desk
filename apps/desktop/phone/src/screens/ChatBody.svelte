<script lang="ts">
  // One chat's body, chosen by the conversation screen's active tab (phone-redesign
  // T3): the live thread with its composer, the compact Tareas card, or the agent
  // cards. The tab is a view of the same chat, so the snapshot and the header stay
  // where they are.
  import type {
    LanguageView,
    PhoneChatDetailView_Serialize as Chat,
  } from '../../../src/phone/contract'
  import type { PhoneCopy } from '../copy'
  import type { ChatView } from '../views'
  import Agents from './Agents.svelte'
  import ChatScreen from './Chat.svelte'
  import Tasks from './Tasks.svelte'

  let {
    view,
    chat,
    now,
    language,
    copy,
    onReload,
    onOpenAgent,
  }: {
    view: ChatView
    chat: Chat | null
    now: number
    language: LanguageView
    copy: PhoneCopy
    onReload: () => void
    onOpenAgent: (of: Chat | null, agent: string) => void
  } = $props()
</script>

{#if chat === null}
  <p class="pwa-empty">
    {view === 'agents' ? copy.emptyAgents : view === 'tasks' ? copy.emptyTasks : copy.emptyThread}
  </p>
{:else if view === 'agents'}
  <Agents
    agents={chat.agents}
    {now}
    {language}
    {copy}
    onOpen={(row) => onOpenAgent(chat, row.id)}
  />
{:else if view === 'tasks'}
  <Tasks agents={chat.agents} {language} {copy} />
{:else}
  <ChatScreen detail={chat} {copy} {onReload} />
{/if}

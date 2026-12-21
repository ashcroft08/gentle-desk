<script lang="ts">
  // One chat's body, chosen by the conversation screen's active tab (phone-redesign
  // T3): the live thread with its composer, the compact Tareas card, or the agent
  // cards. The tab is a view of the same chat, so the snapshot and the header stay
  // where they are.
  import type {
    LanguageView,
    PhoneAgentView_Serialize as Agent,
    PhoneChatDetailView_Serialize as Chat,
  } from '../../../src/phone/contract'
  import { rekeyDraft } from '../composer/draftStore.svelte'
  import type { PhoneCopy } from '../copy'
  import { filesCopy } from '../files/copy'
  import type { ChatView } from '../views'
  import Agents from './Agents.svelte'
  import ChatLoading from './ChatLoading.svelte'
  import ChatScreen from './Chat.svelte'
  import Files from './Files.svelte'
  import Panel from './Panel.svelte'
  import Profile from './Profile.svelte'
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

  /**
   * Whether the snapshot's rows are still on their way (phone-loading-thumbs
   * T5/S6): the phone projection states it as `rows_loaded`, false while a stored
   * chat's history answer has not landed yet - whatever its mark says. A chat
   * with rows, or a loaded zero-row chat, draws the normal screen and its honest
   * empty text. An older snapshot without the field is treated as loaded.
   */
  function pending(detail: Chat): boolean {
    return detail.rows_loaded === false && detail.items.length === 0 && detail.dropped === 0
  }

  function openAgent(row: Agent): void {
    onOpenAgent(chat, row.id)
  }

  // A streaming snapshot may rekey the same chat from `new-N` to its session id
  // while the Dock is swapped out for loading; move the held draft with it.
  let shownChat: string | null = null
  $effect.pre(() => {
    const next = chat?.chat.id ?? null
    if (shownChat !== null && next !== null && shownChat !== next) {
      rekeyDraft(shownChat, next)
    }
    shownChat = next
  })
</script>

{#if chat === null || pending(chat)}
  <ChatLoading {language} {copy} />
{:else}
  <div class="pwa-view" hidden={view !== 'chat'}>
    <ChatScreen detail={chat} {copy} {onReload} />
  </div>
  <div class="pwa-view" hidden={view !== 'tasks'}>
    <Tasks todo={chat.todo} {language} {copy} />
  </div>
  <div class="pwa-view" hidden={view !== 'agents'}>
    <Agents
      agents={chat.agents}
      {now}
      {language}
      {copy}
      onOpen={openAgent}
    />
  </div>
  <div class="pwa-view" hidden={view !== 'panel'}>
    <Panel detail={chat} {language} {now} />
  </div>
  <div class="pwa-view" hidden={view !== 'files'}>
    <Files detail={chat} copy={filesCopy(language)} active={view === 'files'} />
  </div>
  <div class="pwa-view" hidden={view !== 'profile'}>
    <Profile detail={chat} {language} active={view === 'profile'} />
  </div>
{/if}

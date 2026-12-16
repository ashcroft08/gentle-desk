// The header's one line, per screen (phone-access S5; phone-sessions S1, S2, S4):
// the title, the context under it and the arrow's own word.
//
// It is a rule, not state, so it lives outside the shell: every value it reads is
// handed in, and a screen with no snapshot yet says the screen's own name instead
// of an empty line.
import type {
  LanguageView,
  PhoneAgentThreadView_Serialize as AgentThread,
  PhoneChatDetailView_Serialize as Chat,
  PhoneInboxView_Serialize as InboxView,
  PhoneSavedThreadView_Serialize as SavedThread,
  PhoneSavedView_Serialize as SavedView,
} from '../../src/phone/contract'
import type { PhoneCopy } from './copy'
import { agentMeta, contextLine, savedContext } from './format'
import { historySubtitle } from './history'
import type { Route } from './routes'

/** One screen's header: the title, the line under it, and the arrow's word. */
export type Head = { title: string; context: string | null; back: string | null }

/** What the header reads: the open route, and whatever the page holds for it. */
export type HeadWorld = {
  copy: PhoneCopy
  language: LanguageView
  /** The page's one clock: an agent's own time ticks with it. */
  now: number
  /** The chip that is on, as a label: the history's subtitle names it (S8). */
  label: string | null
  inbox: InboxView | null
  chat: Chat | null
  agent: AgentThread | null
  saved: SavedView | null
  thread: SavedThread | null
}

/** The title and the line under it, per screen. */
export function headOf(here: Route, world: HeadWorld): Head {
  const { copy, language, now, label, inbox, chat, agent, saved, thread } = world
  if (here.kind === 'inbox') return { title: copy.chats, context: null, back: null }
  if (here.kind === 'history') {
    return {
      title: copy.history,
      context: saved === null ? null : historySubtitle(saved.total, label, copy),
      back: copy.backToChats,
    }
  }
  if (here.kind === 'saved') {
    const row = thread?.chat ?? saved?.rows.find((entry) => entry.id === here.session)
    return {
      title: row?.title ?? copy.history,
      context: row === undefined ? null : savedContext(row, language, copy),
      back: copy.backToHistory,
    }
  }
  if (here.kind === 'chat') {
    // The agents are a view OF this chat, so the arrow there goes back to the
    // chat and says so; the chat's own arrow goes to the inbox.
    const back = here.view === 'agents' ? copy.backToChat : copy.backToChats
    if (chat !== null) {
      return { title: chat.chat.title, context: contextLine(chat.chat), back }
    }
    const inboxRow = inbox?.chats.find((entry) => entry.id === here.chat)
    if (inboxRow !== undefined) {
      return { title: inboxRow.title, context: contextLine(inboxRow), back }
    }
    // While the chat's first snapshot is on its way, the history row names it
    // when it was opened from there (phone-chat-states S6).
    const savedRow = saved?.rows.find(
      (entry) => entry.id === here.chat || `session:${entry.id}` === here.chat,
    )
    return {
      title: savedRow?.title ?? copy.chats,
      context: savedRow === undefined ? null : savedContext(savedRow, language, copy),
      back,
    }
  }
  // Screen D: the agent's name, and under it the approved meta the agents card
  // writes too (`agentMeta`: the counts and the child's own time, ticking with the
  // page's clock). The thread's title is NOT a header line - the artboard's header
  // is name + meta, and the prompt block already carries what was asked.
  const opened = agent
  return {
    title: opened?.thread.agent ?? copy.agents,
    context: opened === null ? null : agentMeta(opened.agent, now, language),
    back: copy.backToAgents,
  }
}

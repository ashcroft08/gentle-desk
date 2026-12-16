// The inbox's cards, in the artboard's order (phone-access S5, screen A).
//
// The four groups are the desktop's own states, read off the mark T2 chose with
// the window's badge rule: Te necesitan (`NeedsAttention`), Trabajando
// (`Working`, `Queued`, `Opening`), Respuesta nueva (`NewReply`) and Abiertos
// (`Idle`, `Ended`). The ORDER is the artboard's and never the app's: what needs
// the user comes first, whatever order the chats were opened in, and the quiet
// ones are last because they are what a phone is least likely to be opened for.
//
// The chats inside a group keep the app's own order (T2 publishes them in it), so
// nothing here sorts: a list that reorders itself under a thumb is how a reader
// taps the wrong chat.

import type {
  LanguageView,
  PhoneChatView_Serialize as Chat,
  PhoneMarkView,
} from '../../src/phone/contract'
import type { PhoneCopy } from './copy'
import { agoIn } from './format'

/** One card of the inbox. */
export type GroupKey = 'need' | 'working' | 'new' | 'open'

/** The order the artboard draws its four cards in. */
export const GROUP_ORDER: readonly GroupKey[] = ['need', 'working', 'new', 'open']

/** Which card a mark is drawn in - the artboard's own rule. */
export function groupOf(mark: PhoneMarkView): GroupKey {
  switch (mark) {
    case 'NeedsAttention':
      return 'need'
    case 'Working':
    case 'Queued':
    case 'Opening':
      return 'working'
    case 'NewReply':
      return 'new'
    case 'Idle':
    case 'Ended':
      return 'open'
  }
}

/** One group as the inbox draws it: its key and the chats it holds. */
export type Group = { key: GroupKey; chats: Chat[] }

/**
 * The chats of one snapshot, in the four cards. A group with no chat is NOT
 * returned: the artboard draws no empty card, and a heading over nothing is a
 * heading nobody can act on.
 */
export function groups(chats: readonly Chat[]): Group[] {
  const held: Record<GroupKey, Chat[]> = { need: [], working: [], new: [], open: [] }
  for (const chat of chats) held[groupOf(chat.mark)].push(chat)
  return GROUP_ORDER.filter((key) => held[key].length > 0).map((key) => ({
    key,
    chats: held[key],
  }))
}

/** How many chats a snapshot lists but the phone is not showing (`MAX_PHONE_CHATS`). */
export function hiddenChats(total: number, shown: number): number {
  return Math.max(0, total - shown)
}

/**
 * The chats the workspace filter of `S8` lets through: the ones of the selected
 * workspace and - always - the ones that need the reader, because a chat waiting
 * on an answer outranks where it lives (the artboard's rule, screen G1).
 *
 * The order is the app's and never the filter's: a list that reorders itself when
 * a chip is tapped is how a reader taps the wrong chat.
 */
export function visible(chats: readonly Chat[], filter: string | null): Chat[] {
  if (filter === null) return [...chats]
  return chats.filter((chat) => chat.workspace_id === filter || chat.mark === 'NeedsAttention')
}

/**
 * Whether a chat that survived the filter comes from ANOTHER workspace: its row
 * then says where it is from on its own second line (screen G1), so a chat drawn
 * outside the chosen workspace never reads as one of its chats.
 */
export function foreign(chat: Chat, filter: string | null): boolean {
  return filter !== null && chat.workspace_id !== filter
}

/**
 * The tag at the right of a card: a working chat says it is live, and every
 * other one shows how long ago it moved. `null` when there is no age to show.
 */
export function cardTag(chat: Chat, language: LanguageView, copy: PhoneCopy): string | null {
  if (chat.mark === 'Working' || chat.mark === 'Queued' || chat.mark === 'Opening') return copy.live
  return agoIn(chat.age_ms, language)
}

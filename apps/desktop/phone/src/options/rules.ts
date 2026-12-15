// The chat options rules as pure functions (phone-new-chat S5, T3): when a close
// must ask first, what the sheet header says, and how long a long press waits.
import type {
  LanguageView,
  PhoneChatView_Serialize as Chat,
  PhoneMarkView,
} from '../../../src/phone/contract'
import { agoIn, SEP } from '../format'
import type { ChatOptionsCopy } from './copy'

/** Half a second: the phone's own long-press budget. */
export const LONG_PRESS_MS = 500

/** A working chat or one waiting on a question asks before closing. */
export function needsConfirm(mark: PhoneMarkView): boolean {
  return (
    mark === 'Working' ||
    mark === 'Queued' ||
    mark === 'Opening' ||
    mark === 'NeedsAttention'
  )
}

/** The folder and quiet time under the chat's title in the options sheet. */
export function optionsSub(
  chat: Chat,
  language: LanguageView,
  copy: ChatOptionsCopy,
): string | null {
  const age = agoIn(chat.age_ms, language)
  const quiet = age === null ? '' : age === 'ahora' || age === 'now' ? copy.quietNow : copy.quiet(age)
  const parts = [chat.workspace?.trim() ?? '', quiet].filter((part) => part !== '')
  return parts.length === 0 ? null : parts.join(` ${SEP} `)
}

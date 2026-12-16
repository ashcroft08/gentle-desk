// The look and the words on the phone (phone-access S5): the desktop's own
// language and theme, painted on this page.
//
// Every snapshot of every screen carries both, and neither is chosen on the phone:
// the theme is written where `theme.css` selects it (`data-theme` on the root
// element, plus the page's own `lang`), and the language is handed to the same
// store the reused components read (`i18n/language.svelte`). The last snapshot that
// arrived is the one that says what the page looks like, so a screen that reads
// once (the history, one stored session) says it too - and a page opened straight
// at a stored session takes it from the list it reads beside it.
//
// It is a rune module (the same shape as `composer/voice.svelte.ts`), called once
// during the component's init.
import type {
  LanguageView,
  PhoneAgentThreadView_Serialize as AgentThread,
  PhoneChatDetailView_Serialize as Chat,
  PhoneChromeView,
  PhoneInboxView_Serialize as InboxView,
  PhoneSavedThreadView_Serialize as SavedThread,
  PhoneSavedView_Serialize as SavedView,
} from '../../src/phone/contract'
import { adoptLanguage } from '../../src/i18n/language.svelte'
import { phoneCopy } from './copy'
import { phoneLocale, resolvePhoneLanguage } from './language'
import type { Route } from './routes'

/** The look and the words the open screen's own snapshot carried. */
export type LookHost = {
  route: () => Route
  inbox: () => InboxView | null
  chat: () => Chat | null
  agent: () => AgentThread | null
  saved: () => SavedView | null
  thread: () => SavedThread | null
}

export function createLook(host: LookHost) {
  const chrome = $derived(chromeOf(host))
  const language = $derived<LanguageView>(
    resolvePhoneLanguage(chrome?.language, phoneLocale()),
  )
  const copy = $derived(phoneCopy(language))

  $effect(() => {
    const next = language
    adoptLanguage(next)
    document.documentElement.lang = next
    const look = chrome
    if (look !== null) document.documentElement.dataset.theme = look.theme
  })

  return {
    get chrome() {
      return chrome
    },
    get copy() {
      return copy
    },
    get language() {
      return language
    },
  }
}

/**
 * The chrome the open screen's snapshot carries.
 *
 * A stored session is the one screen with two possible sources: its own transcript
 * once the read answered, and the list under it until then - a page opened
 * straight at `#/history/<id>` has no other snapshot to take the look from.
 */
function chromeOf(host: LookHost): PhoneChromeView | null {
  const here = host.route()
  if (here.kind === 'inbox') return host.inbox()?.chrome ?? null
  // While a chat's first snapshot is on its way, the saved list it may have been
  // opened from carries the same desktop look, so the loading screen keeps it.
  if (here.kind === 'chat') return host.chat()?.chrome ?? host.saved()?.chrome ?? null
  if (here.kind === 'agent') return host.agent()?.chrome ?? null
  if (here.kind === 'history') return host.saved()?.chrome ?? null
  return host.thread()?.chrome ?? host.saved()?.chrome ?? null
}

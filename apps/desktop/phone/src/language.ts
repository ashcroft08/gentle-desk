// The phone's language selection (phone-splash S1). The desktop's chosen
// language travels in every snapshot; until the first snapshot arrives the phone
// uses its own browser language with the app's existing ES/EN rule.
import type { LanguageView } from '../../src/phone/contract'
import { detectLanguage } from '../../src/i18n/language.svelte'

/** The desktop's own language when it carries one, else the phone's locale rule. */
export function resolvePhoneLanguage(
  desktop: LanguageView | null | undefined,
  phoneLocale: string | null | undefined,
): LanguageView {
  if (desktop === 'es' || desktop === 'en') return desktop
  return detectLanguage(phoneLocale)
}

/** The browser's language tag, or `null` where there is no browser API. */
export function phoneLocale(): string | null {
  return typeof navigator === 'undefined' ? null : navigator.language
}

// The Usage pane's words (Límites de uso). Plain, and no file name of anyone's:
// the user is told what the numbers are, where they come from, and what the one
// button does.
//
// 0.2.0 (S3, D4): those words are written in BOTH languages here - one dictionary
// per language and a builder that answers the whole object, so the lines that
// carry the shell's own reason, plan and countdown stay functions and no
// string-keyed lookup is introduced. The Spanish column is neutral - no voseo,
// no regionalisms - and keeps its accents.
//
// The rule the pane repeats wherever it can: a provider without credentials is
// drawn as "no data", never as a used-up plan.
//
// What does NOT move: the plan names, the shares and the wait itself, which are
// the shell's own readings (D7). Provider ids are mapped to brand names for
// presentation only by `providerName`; the raw id stays the row identity. The
// pane owns the wording around them (window labels and countdown wording).
import type { LanguageView } from '../contract/bindings'

/** The Usage pane's own words for one language. */
export interface UsageCopy {
  /** The modal header: its title and the refresh action. */
  title: string
  refresh: string
  /** Before the first answer, and while the read runs (the shell's own sources). */
  reading: string
  /**
   * The one reason line the pane draws, for both the read that could not happen
   * (something was unreadable) and the answer it could not use (a run that failed,
   * a document of another shape): the shell's own words follow the colon, so the
   * sentence never repeats them.
   */
  cannotRead: (reason: string) => string
  /** Nothing asked the sources anything yet (the section was never opened). */
  notRead: string
  /** The package is not there: one line, the install button and the retry. */
  missing: string
  missingWhy: string
  install: string
  installNote: string
  /** The retry action the states that need it offer. */
  checkAgain: string
  retrySafe: string
  /** The window labels the pane owns; unknown shell labels travel untouched. */
  week: string
  credits: string
  fiveHours: string
  /** "resets now" / "resets in 4h": the wording around the shell's wait. */
  resetsNow: string
  resetsIn: (wait: string) => string
  /** One provider's own words: its plan, a no-data answer, and a reached limit. */
  plan: (plan: string) => string
  noData: string
  noDataWhy: string
  limitReached: string
  providerFailed: string
  /** The sources answered, and named no provider at all. */
  noProviders: string
  /**
   * One provider answered, and it reported no window at all (L7, D3): its own
   * sentence, never the line above, which is about the whole read.
   */
  noWindows: string
}

/** English: the words the pane draws. */
const ENGLISH: UsageCopy = {
  title: 'Usage limits',
  refresh: 'Refresh',
  reading: 'Reading the usage...',
  cannotRead: (reason) => `Could not read the usage: ${reason}`,
  notRead: 'The usage has not been read yet.',
  missing: 'The usage sources are not installed.',
  missingWhy:
    "They are the shell's own sources: the same ones its subscription panel reads. This app never installs anything silently, so the button opens a terminal window with the install command and you decide there.",
  install: 'Install in terminal',
  installNote:
    "Install opens a terminal window and runs the shell's own installer; read what it says there.",
  checkAgain: 'Check again',
  retrySafe: 'Checking again is safe.',
  week: 'Weekly',
  credits: 'Credits',
  fiveHours: '5 h',
  resetsNow: 'resets now',
  resetsIn: (wait) => `resets in ${wait}`,
  plan: (plan) => plan,
  noData: 'No data',
  noDataWhy: 'A provider without credentials reports no data, never 0%.',
  limitReached: 'Limit reached',
  providerFailed: 'Could not read this provider',
  noProviders: 'The usage sources are not reporting any provider right now.',
  noWindows: 'No windows',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
const SPANISH: typeof ENGLISH = {
  title: 'Límites de uso',
  refresh: 'Actualizar',
  reading: 'Leyendo el uso...',
  cannotRead: (reason) => `No se pudo leer el uso: ${reason}`,
  notRead: 'Todavía no se ha leído el uso.',
  missing: 'Las fuentes de uso no están instaladas.',
  missingWhy:
    'Son las propias fuentes de la shell: las mismas que lee su panel de suscripción. Esta app nunca instala nada en silencio, así que el botón abre una ventana de terminal con el comando de instalación y tú decides allí.',
  install: 'Instalar en la terminal',
  installNote:
    'Instalar abre una ventana de terminal y ejecuta el instalador de la shell; lee lo que dice allí.',
  checkAgain: 'Comprobar de nuevo',
  retrySafe: 'Volver a comprobar es seguro.',
  week: 'Semanal',
  credits: 'Créditos',
  fiveHours: '5 h',
  resetsNow: 'reinicia ahora',
  resetsIn: (wait) => `reinicia en ${wait}`,
  // The plan/account name is the shell's reading and is drawn untouched (D7).
  plan: (plan) => plan,
  noData: 'Sin datos',
  noDataWhy: 'Un proveedor sin credenciales informa "sin datos", nunca 0%.',
  limitReached: 'Límite alcanzado',
  providerFailed: 'No se pudo leer este proveedor',
  noProviders: 'Las fuentes de uso no informan de ningún proveedor ahora mismo.',
  noWindows: 'Sin ventanas',
}

/**
 * The approved brand name for a usage-source id, for the card heading only.
 * Presentation-only: the raw id stays the row identity, key and sort key. Any
 * other id travels exactly as the source sent it, in both languages.
 */
const PROVIDER_NAMES: Map<string, string> = new Map([
  ['antigravity', 'Gemini'],
  ['commandcode', 'Command Code'],
  ['claude-bridge', 'Claude'],
])

/** The card heading for a provider id: its brand name when known, else the id. */
export function providerName(id: string): string {
  return PROVIDER_NAMES.get(id) ?? id
}

/** The pane's own words in `language`, the whole dictionary at once (D4). */
export function usageCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}

/** The pane's label for a window the shell reported, in the current language. */
export function windowLabel(copy: UsageCopy, label: string): string {
  const key = label.trim().toLowerCase()
  if (key === 'week') return copy.week
  if (key === 'billing') return copy.credits
  if (key === '5h' || key === '5 h') return copy.fiveHours
  return label
}

/**
 * The countdown in the current language, keeping the shell's own wait word
 * ("4h", "7d") intact. An unknown phrase travels untouched rather than guessed.
 */
export function countdownText(copy: UsageCopy, resets: string | null): string | null {
  if (resets === null) return null
  const text = resets.trim()
  if (text === 'resets now' || text === 'reinicia ahora') return copy.resetsNow
  for (const prefix of ['resets in ', 'reinicia en ']) {
    if (text.startsWith(prefix)) return copy.resetsIn(text.slice(prefix.length))
  }
  return resets
}

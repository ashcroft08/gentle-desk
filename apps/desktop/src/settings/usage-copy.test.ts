// The Usage pane's own words (0.2.0, S3 and D4; Límites de uso): the pane's
// states, its actions, the modal header (title, Now, refresh), the provider
// card's plan and badge, the window labels and the countdown wording live in ONE
// language-keyed dictionary. This file pins the two columns and the pure
// mapping helpers; the words a DRAWN pane shows are pinned in
// `usage-copy.flip.test.ts`.
//
// The English column is quoted literally. Provider names, plan names, shares
// and the wait itself are the shell's own readings and travel through these
// words unchanged (D7).
import { describe, expect, it } from 'vitest'
import { countdownText, usageCopy, windowLabel } from './usage-copy'

/** The English words, exactly as the pane draws them. */
const ENGLISH = {
  title: 'Usage limits',
  now: 'Now',
  refresh: 'Refresh',
  reading: 'Reading the usage...',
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
  noData: 'No data',
  noDataWhy: 'A provider without credentials reports no data, never 0%.',
  limitReached: 'Limit reached',
  providerFailed: 'Could not read this provider',
  noProviders: 'The usage sources are not reporting any provider right now.',
  noWindows: 'No windows',
  note: "These numbers come from the shell's own sources, the same ones its subscription panel reads: one row per window, with the share used and when it resets.",
}

/** The Spanish words: neutral Spanish, accents allowed. */
const SPANISH = {
  title: 'Límites de uso',
  now: 'Ahora',
  refresh: 'Actualizar',
  reading: 'Leyendo el uso...',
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
  noData: 'Sin datos',
  noDataWhy: 'Un proveedor sin credenciales informa "sin datos", nunca 0%.',
  limitReached: 'Límite alcanzado',
  providerFailed: 'No se pudo leer este proveedor',
  noProviders: 'Las fuentes de uso no informan de ningún proveedor ahora mismo.',
  noWindows: 'Sin ventanas',
  note: 'Estos números vienen de las propias fuentes de la shell, las mismas que lee su panel de suscripción: una fila por ventana, con la parte usada y cuándo se reinicia.',
}

/** The plain words of one language: the functions below carry a name or value. */
const WORDS = Object.keys(ENGLISH) as (keyof typeof ENGLISH)[]

/** Nothing in the pane is spelled the same in both languages. */
const SAME_IN_BOTH = new Set<keyof typeof ENGLISH>(['fiveHours'])

/** The words of one language, as a template reads them. */
function words(language: 'en' | 'es'): Record<string, string> {
  const copy = usageCopy(language)
  return Object.fromEntries(WORDS.map((word) => [word, copy[word]]))
}

describe('the usage copy', () => {
  it('draws the English words', () => {
    expect(words('en')).toEqual(ENGLISH)
  })

  it('draws Spanish for the same shape', () => {
    expect(words('es')).toEqual(SPANISH)
  })

  it('translates every word: nothing is left in English', () => {
    const english = usageCopy('en')
    const spanish = usageCopy('es')

    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const word of WORDS) {
      if (SAME_IN_BOTH.has(word)) {
        expect(spanish[word], word).toBe(english[word])
        continue
      }
      expect(spanish[word], word).not.toBe(english[word])
    }
  })

  it('wraps the shell own reason after the colon, word for word in both languages', () => {
    const reason = 'permission denied'

    expect(usageCopy('en').cannotRead(reason)).toBe(`Could not read the usage: ${reason}`)
    expect(usageCopy('es').cannotRead(reason)).toBe(`No se pudo leer el uso: ${reason}`)
    expect(usageCopy('en').cannotRead(reason)).toContain(reason)
    expect(usageCopy('es').cannotRead(reason)).toContain(reason)
  })

  it('names a plan with the shell own plan name, word for word in both languages', () => {
    // The plan/account name is the shell's reading and is never rewritten (D7).
    expect(usageCopy('en').plan('Individual')).toBe('Individual')
    expect(usageCopy('es').plan('Individual')).toBe('Individual')
    expect(usageCopy('en').plan('Plan Pro')).toBe('Plan Pro')
    expect(usageCopy('es').plan('Plan Pro')).toBe('Plan Pro')
  })

  it('words the countdown in the language of the pane', () => {
    expect(usageCopy('en').resetsIn('4h')).toBe('resets in 4h')
    expect(usageCopy('es').resetsIn('4h')).toBe('reinicia en 4h')
    expect(usageCopy('en').resetsNow).toBe('resets now')
    expect(usageCopy('es').resetsNow).toBe('reinicia ahora')
  })

  it('maps the shell window labels to the pane language and leaves unknown ones whole', () => {
    expect(windowLabel(usageCopy('en'), 'week')).toBe('Weekly')
    expect(windowLabel(usageCopy('es'), 'week')).toBe('Semanal')
    expect(windowLabel(usageCopy('en'), 'billing')).toBe('Credits')
    expect(windowLabel(usageCopy('es'), 'billing')).toBe('Créditos')
    expect(windowLabel(usageCopy('en'), '5h')).toBe('5 h')
    expect(windowLabel(usageCopy('es'), '5h')).toBe('5 h')
    expect(windowLabel(usageCopy('es'), 'custom')).toBe('custom')
  })

  it('rewrites only the countdown wording, keeping the wait and the null intact', () => {
    expect(countdownText(usageCopy('en'), 'resets in 4h')).toBe('resets in 4h')
    expect(countdownText(usageCopy('es'), 'resets in 4h')).toBe('reinicia en 4h')
    expect(countdownText(usageCopy('en'), 'reinicia en 4h')).toBe('resets in 4h')
    expect(countdownText(usageCopy('es'), 'resets now')).toBe('reinicia ahora')
    expect(countdownText(usageCopy('en'), 'reinicia ahora')).toBe('resets now')
    expect(countdownText(usageCopy('es'), null)).toBeNull()
    expect(countdownText(usageCopy('es'), 'otra frase')).toBe('otra frase')
  })
})

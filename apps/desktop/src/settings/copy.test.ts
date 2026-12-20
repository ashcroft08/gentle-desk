// The Settings dialog's own words (0.2.0, S2, S3 and D4): the dialog's title, the
// rail's accessible name, each section's title and hint, the app's name, the
// version line and Close live in ONE language-keyed dictionary,
// the same shape the sidebar took in T6. This file pins the two columns and the one
// line that carries a version; the words a DRAWN dialog shows are pinned in
// `copy.flip.test.ts`.
//
// The English column is quoted literally: it is what the dialog has drawn since
// settings-dialog L4, so a change of copy is a change here. The version NUMBER is
// not a word of this module: it arrives from the bridge and is only wrapped (D7).
import { describe, expect, it } from 'vitest'
import { settingsCopy } from './copy'
import type { Section } from './sections'

/** The English words, exactly as the dialog drew them before 0.2.0. */
const ENGLISH = {
  languageGroup: 'App language',
  settings: 'Settings',
  railLabel: 'Settings sections',
  searchLabel: 'Find a setting',
  searchPlaceholder: 'Find a setting…',
  noMatches: 'No settings match.',
  controlResults: 'Matching settings',
  // The rail's update dot said in words (packages-status S8): the entry's own
  // description, since the entry's NAME must stay the word it has always been.
  updateWaiting: 'An update is available',
  themeGroup: 'Theme',
  appName: 'Gentle Shell Desktop',
  versionUnknown: 'Version unknown',
  // The About pane's repository row and the What's-new button (S9, L7 D7).
  repository: 'Repository',
  whatsNew: 'What is new in this version',
  close: 'Close',
}

/** The Spanish words: neutral Spanish, accents allowed. */
const SPANISH = {
  languageGroup: 'Idioma de la app',
  settings: 'Ajustes',
  railLabel: 'Secciones de ajustes',
  searchLabel: 'Buscar un ajuste',
  searchPlaceholder: 'Buscar un ajuste…',
  noMatches: 'Ningún ajuste coincide.',
  controlResults: 'Ajustes coincidentes',
  updateWaiting: 'Hay una actualización disponible',
  themeGroup: 'Tema',
  appName: 'Gentle Shell Desktop',
  versionUnknown: 'Versión desconocida',
  repository: 'Repositorio',
  whatsNew: 'Novedades de esta versión',
  close: 'Cerrar',
}

/** Each section's word in the rail and its one-line hint, per language. */
const ENGLISH_TITLES: Record<Section, string> = {
  // General opens the rail in 0.9.0 (general S1): the environment check.
  general: 'General',
  appearance: 'Appearance',
  terminal: 'Terminal',
  files: 'Files and editor',
  updates: 'Updates',
  packages: 'Packages',
  account: 'Account',
  language: 'Language',
  notifications: 'Notifications',
  phone: 'Phone',
  data: 'Data and backup',
  about: 'About',
}

const SPANISH_TITLES: Record<Section, string> = {
  general: 'General',
  appearance: 'Apariencia',
  terminal: 'Terminal',
  files: 'Archivos y editor',
  updates: 'Actualizaciones',
  packages: 'Paquetes',
  account: 'Cuenta',
  language: 'Idioma',
  notifications: 'Notificaciones',
  phone: 'Celular',
  data: 'Datos y respaldo',
  about: 'Acerca de',
}

const ENGLISH_HINTS: Record<Section, string> = {
  // Verbatim from the approved artboard's G4 table (0.9.0 general S2).
  general: 'What this app needs on the machine, and how to fix what is missing.',
  appearance: 'The look of this window.',
  terminal: 'The shell new tabs start, and how the terminal looks and behaves.',
  files: 'How the editor draws files, and which view markdown opens in.',
  updates: 'What this machine runs, and whether something newer is out.',
  packages: 'Install or manage pi packages through gentle-shell, with the bash output live.',
  account: 'Which providers are signed in, and where to sign in or out.',
  language: 'The words this app says, in English or Spanish.',
  notifications: 'A tone and a system notification while the window is not in front.',
  phone:
    'Watch your chats and agents live from the phone, over your Tailscale network. Only while this app is open.',
  data: 'Your config folder, an export you can keep, and the local caches.',
  about: 'Which build this is.',
}

const SPANISH_HINTS: Record<Section, string> = {
  general: 'Lo que esta app necesita en la máquina, y cómo se arregla lo que falta.',
  appearance: 'El aspecto de esta ventana.',
  terminal: 'El shell con el que abren las pestañas nuevas, y cómo se ve y se comporta la terminal.',
  files: 'Cómo dibuja el editor los archivos y en qué vista abre el markdown.',
  updates: 'Lo que corre en esta máquina y si hay algo más nuevo.',
  packages: 'Instala o administra paquetes de pi con gentle-shell y su salida bash en vivo.',
  account: 'Qué proveedores tienen sesión abierta y dónde iniciar o cerrar sesión.',
  language: 'Las palabras de esta app, en inglés o en español.',
  notifications: 'Un tono y un aviso del sistema cuando la ventana no está al frente.',
  phone:
    'Mira tus chats y agentes en vivo desde el celular, a través de tu red de Tailscale. Solo mientras esta app está abierta.',
  data: 'Tu carpeta de configuración, una exportación que puedes guardar y las cachés locales.',
  about: 'Qué versión es esta.',
}

/** The plain words of one language: the two records are pinned below them. */
const WORDS = Object.keys(ENGLISH) as (keyof typeof ENGLISH)[]

/** The app's own NAME is the same in both languages: a name is never translated. */
const SAME_IN_BOTH = new Set<keyof typeof ENGLISH>(['appName'])

/**
 * A section whose WORD is the same in both languages. General is one: the G4
 * table spells it `General` in the two columns (0.9.0 general S1), and a rail
 * entry the two languages agree on is a name, not a translation that was missed.
 */
const SAME_TITLE = new Set<Section>(['general', 'terminal'])

/** The words of one language, as a template reads them. */
function words(language: 'en' | 'es'): Record<string, string> {
  const copy = settingsCopy(language)
  return Object.fromEntries(WORDS.map((word) => [word, copy[word]]))
}

describe('the settings copy', () => {
  it('draws the English words the dialog already had', () => {
    const copy = settingsCopy('en')

    expect(words('en')).toEqual(ENGLISH)
    expect(copy.titles).toEqual(ENGLISH_TITLES)
    expect(copy.hints).toEqual(ENGLISH_HINTS)
    expect(copy.version('0.1.9')).toBe('Version 0.1.9')
  })

  it('draws Spanish for the same shape', () => {
    const copy = settingsCopy('es')

    expect(words('es')).toEqual(SPANISH)
    expect(copy.titles).toEqual(SPANISH_TITLES)
    expect(copy.hints).toEqual(SPANISH_HINTS)
    expect(copy.version('0.1.9')).toBe('Versión 0.1.9')
  })

  it('translates every word: nothing is left in English', () => {
    const english = settingsCopy('en')
    const spanish = settingsCopy('es')

    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const word of WORDS) {
      if (SAME_IN_BOTH.has(word)) {
        expect(spanish[word], word).toBe(english[word])
        continue
      }
      expect(spanish[word], word).not.toBe(english[word])
    }
    for (const section of Object.keys(english.titles) as Section[]) {
      if (SAME_TITLE.has(section)) {
        expect(spanish.titles[section], `the title of ${section}`).toBe(english.titles[section])
      } else {
        expect(spanish.titles[section], `the title of ${section}`).not.toBe(english.titles[section])
      }
      expect(spanish.hints[section], `the hint of ${section}`).not.toBe(english.hints[section])
    }
  })
})

// The Settings dialog's words (settings-dialog S2-S6; 0.1.12 S1-S7; 0.2.0 S2/S3/S4).
// The dialog's own rail - each section's title and its one-line hint - is written
// in BOTH languages here, because it is the section that changes the language:
// choosing one has to redraw these words in the same tick (0.2.0, S2), so they
// cannot be a single set of constants (D4).
//
// The shape is one dictionary per language and a builder that answers the whole
// object for a language, so every entry stays a plain string (or the one line that
// carries a version) and no string-keyed lookup is introduced. The English column
// is what the dialog has drawn since settings-dialog L4, unchanged; the Spanish one
// is neutral - no voseo, no regionalisms - and keeps its accents.
//
// What does NOT move: the version NUMBER, which the bridge sends and this module
// only wraps (D7), and the app's own NAME, which is a name in both languages.
import type { LanguageView } from '../contract/bindings'
import type { Section } from './sections'

/** The dialog's own words for one language. */
export interface SettingsCopy {
  /** The name of the Language section's choice group. */
  languageGroup: string
  /** The dialog's title, and the gear that opens it: one word with one owner. */
  settings: string
  /** The rail's accessible name: the dialog's title already says Settings. */
  railLabel: string
  /**
   * The search field's own words (settings-dialog follow-up): the name a screen
   * reader announces, and the placeholder the empty field draws. Both are the
   * reference's "Find a setting…", which is what the field DOES - it finds one,
   * it never changes one.
   */
  searchLabel: string
  searchPlaceholder: string
  /** The one quiet line when the query leaves no entry in the rail. */
  noMatches: string
  /** The group of matching CONTROL rows under the rail (settings-improvements S2). */
  controlResults: string
  /**
   * The rail's update dot in words (packages-status S8, T5): the
   * "Actualizaciones" entry's DESCRIPTION while something waits, so the promise
   * is never the colour alone. The entry's own name is not touched - it stays
   * the word it has always been, which is what a user and a test look it up by.
   */
  updateWaiting: string
  /** The name of the theme card grid in the Appearance section. */
  themeGroup: string
  /** Each section's word, for the rail entry and the pane's heading. */
  titles: Record<Section, string>
  /** Each section's one-line hint, drawn at the top of its pane (L4). */
  hints: Record<Section, string>
  /**
   * The app's name, as the About section says it (S5): the same name the window's
   * title and the installer carry, and a name is never translated.
   */
  appName: string
  /** The running version, from the bridge: the one this run runs as (S5). */
  version: (version: string) => string
  /** What the version line says while the bridge has named none: never a guess. */
  versionUnknown: string
  /**
   * The About pane's repository row (settings-redesign S9): the link's name, and a
   * link's name is a word of this app, so it is translated. The address it opens is
   * not a word and never changes.
   */
  repository: string
  /**
   * The What's-new button's label (D6, D7): the About pane's one button, which asks
   * the shell for the running version's notes and has no note under it.
   */
  whatsNew: string
  close: string
}

/** English: the words the dialog already drew. */
const ENGLISH: SettingsCopy = {
  languageGroup: 'App language',
  settings: 'Settings',
  railLabel: 'Settings sections',
  searchLabel: 'Find a setting',
  searchPlaceholder: 'Find a setting…',
  noMatches: 'No settings match.',
  controlResults: 'Matching settings',
  updateWaiting: 'An update is available',
  themeGroup: 'Theme',
  titles: {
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
  },
  hints: {
    // Verbatim from the approved artboard's G4 table (0.9.0 general S2).
    general: 'What this app needs on the machine, and how to fix what is missing.',
    appearance: 'The look of this window.',
    // settings-improvements T2: the two surfaces the window opens into.
    terminal: 'The shell new tabs start, and how the terminal looks and behaves.',
    files: 'How the editor draws files, and which view markdown opens in.',
    updates: 'What this machine runs, and whether something newer is out.',
    packages: 'Install or manage pi packages through gentle-shell, with the bash output live.',
    account: 'Which providers are signed in, and where to sign in or out.',
    language: 'The words this app says, in English or Spanish.',
    // The pane's one-line hint, verbatim from the approved artboard (01-pane).
    notifications: 'A tone and a system notification while the window is not in front.',
    // The pane's one-line hint, verbatim from the approved artboard's own hint
    // (`design/phone-access/01-settings.html`).
    phone: 'Watch your chats and agents live from the phone, over your Tailscale network. Only while this app is open.',
    data: 'Your config folder, an export you can keep, and the local caches.',
    about: 'Which build this is.',
  },
  appName: 'Gentle Shell Desktop',
  version: (version) => `Version ${version}`,
  versionUnknown: 'Version unknown',
  repository: 'Repository',
  whatsNew: 'What is new in this version',
  close: 'Close',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
const SPANISH: typeof ENGLISH = {
  languageGroup: 'Idioma de la app',
  settings: 'Ajustes',
  railLabel: 'Secciones de ajustes',
  searchLabel: 'Buscar un ajuste',
  searchPlaceholder: 'Buscar un ajuste…',
  noMatches: 'Ningún ajuste coincide.',
  controlResults: 'Ajustes coincidentes',
  updateWaiting: 'Hay una actualización disponible',
  themeGroup: 'Tema',
  titles: {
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
  },
  hints: {
    general: 'Lo que esta app necesita en la máquina, y cómo se arregla lo que falta.',
    appearance: 'El aspecto de esta ventana.',
    terminal:
      'El shell con el que abren las pestañas nuevas, y cómo se ve y se comporta la terminal.',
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
  },
  appName: 'Gentle Shell Desktop',
  version: (version) => `Versión ${version}`,
  versionUnknown: 'Versión desconocida',
  repository: 'Repositorio',
  whatsNew: 'Novedades de esta versión',
  close: 'Cerrar',
}

/** The dialog's own words in `language`, the whole dictionary at once (D4). */
export function settingsCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}

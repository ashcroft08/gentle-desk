// The safe settings screen's words (pwa-parity S11, T13b), in both languages.
// Labels shared with the desktop panes come from their own pure copy modules;
// the phone's own notes, section names and failure sentences live here.
import type {
  FontSizeView,
  FontView,
  LanguageView,
  PhonePushNetworkView,
  PhonePushOutcomeView,
  ProviderStatusView,
  TerminalCursorStyleView,
  TerminalRightClickView,
  TerminalShellView,
  ThemeView,
} from '../../../src/phone/contract'
import { accountCopy } from '../../../src/settings/account-copy'
import { fontCopy } from '../../../src/settings/font-copy'
import { notificationsCopy } from '../../../src/settings/notifications-copy'
import { filesPrefsCopy, terminalPrefsCopy } from '../../../src/settings/prefs-copy'
import { themeLabelsCopy } from '../../../src/theme/themes'

export interface SettingsCopy {
  title: string
  loading: string
  retry: string
  reset: string
  loadErrors: Record<'network' | 'missing' | 'refused', string>
  sections: Record<'appearance' | 'language' | 'notifications' | 'terminal' | 'editor' | 'phone' | 'account' | 'data', string>
  appearance: { themeLabel: string; fontLabel: string; sizeLabel: string; themes: Record<ThemeView, string>; families: Record<FontView, string>; sizes: Record<FontSizeView, string> }
  language: { label: string; auto: string; autoNote: string }
  notifications: { label: string; whenUnfocused: string; off: string }
  terminal: { shell: string; shells: Record<TerminalShellView, string>; font: string; fontOption: (n: number) => string; scrollback: string; scrollbackOption: (n: number) => string; blink: string; cursor: string; cursorStyles: Record<TerminalCursorStyleView, string>; rightClickGroup: string; rightClick: Record<TerminalRightClickView, string>; note: string }
  editor: { markdown: string; markdownViews: Record<'preview' | 'split' | 'edit', string>; font: string; fontOption: (n: number) => string; tab: string; tabOption: (n: number) => string; wrap: string; highlight: string; highlightOption: (n: number) => string; highlightNote: string; note: string }
  phone: { pushLabel: string; pushOn: string; pushOff: string; note: string; devices: string; noDevices: string; created: (when: string) => string; lastPush: (when: string) => string; lastResult: (what: string, when: string) => string; noPushYet: string; outcomes: Record<PhonePushOutcomeView, string>; networks: Record<PhonePushNetworkView, string>; remove: string; test: string; deviceGone: string }
  account: { note: string; statuses: Record<ProviderStatusView, string>; noProviders: string }
  data: { export: string; exportShort: string; exportNote: string; exportBusy: string; exported: string; exportFailed: string; import: string; importShort: string; importNote: string; importBusy: string; imported: string; importInvalid: string; importFailed: string }
  actionFailed: { network: string; tooMany: string; unavailable: string; refused: string; gone: string }
}

function build(language: LanguageView, own: Omit<SettingsCopy, 'appearance' | 'notifications' | 'terminal' | 'editor' | 'account'>): SettingsCopy {
  const fonts = fontCopy(language)
  const term = terminalPrefsCopy(language)
  const edit = filesPrefsCopy(language)
  const acct = accountCopy(language)
  const notes = notificationsCopy(language)
  return {
    ...own,
    appearance: {
      themeLabel: language === 'es' ? 'Tema' : 'Theme',
      fontLabel: language === 'es' ? 'Tipografía' : 'Font',
      sizeLabel: language === 'es' ? 'Tamaño de letra de la app' : 'App font size',
      themes: themeLabelsCopy(language),
      families: { ...fonts.families, system: language === 'es' ? 'Del sistema' : 'System default' },
      sizes: fonts.steps,
    },
    notifications: { label: notes.group, whenUnfocused: language === 'es' ? 'Ventana inactiva' : 'Window inactive', off: notes.off },
    terminal: {
      shell: term.shellGroup,
      shells: term.shells,
      font: term.fontGroup,
      fontOption: (n) => `${n}px`,
      scrollback: term.scrollbackGroup,
      scrollbackOption: term.scrollbackOption,
      blink: term.cursorBlink,
      cursor: term.cursorGroup,
      cursorStyles: term.cursorStyles,
      rightClickGroup: term.rightClickGroup,
      rightClick: term.rightClick,
      note: term.resetNote,
    },
    editor: {
      markdown: edit.markdownGroup,
      markdownViews: edit.markdownViews,
      font: edit.fontGroup,
      fontOption: (n) => `${n}px`,
      tab: edit.tabGroup,
      tabOption: edit.tabOption,
      wrap: edit.wrapGroup,
      highlight: edit.highlightGroup,
      highlightOption: edit.highlightOption,
      highlightNote: edit.highlightNote,
      note: edit.resetNote,
    },
    account: {
      note: language === 'es' ? 'Iniciar o cerrar sesión se hace en la app de la computadora.' : 'Signing in or out happens in the app on the computer.',
      statuses: {
        Ready: acct.connected,
        NotReady: acct.notReady,
        Unverified: acct.unverified,
        Invalid: acct.invalid,
        Error: acct.error,
      },
      noProviders: acct.noProviders,
    },
  }
}

const EN_OWN: Omit<SettingsCopy, 'appearance' | 'notifications' | 'terminal' | 'editor' | 'account'> = {
  title: 'Settings',
  loading: 'Loading settings\u2026',
  retry: 'Retry',
  reset: 'Reset',
  loadErrors: {
    network: 'Could not reach the computer. Check the connection.',
    missing: 'Settings are not available on this computer.',
    refused: 'The computer did not return the settings.',
  },
  sections: { appearance: 'Appearance', language: 'Language', notifications: 'Notifications', terminal: 'Terminal', editor: 'Editor', phone: 'Phone', account: 'Account', data: 'Data' },
  language: { label: 'App language', auto: 'Automatic', autoNote: 'Automatic follows the system language.' },
  phone: {
    pushLabel: 'Push notifications',
    pushOn: 'On: notifications can arrive on this phone.',
    pushOff: 'Off: nothing is sent to the push service.',
    note: 'Phone access and the secret prefix stay on the computer.',
    devices: 'Subscribed devices',
    noDevices: 'No devices are subscribed.',
    created: (when) => `Created ${when}`,
    lastPush: (when) => `Last push ${when}`,
    lastResult: (what, when) => (when === '' ? `Last result: ${what}` : `Last result: ${what} (${when})`),
    noPushYet: 'No push sent yet',
    outcomes: { ok: 'Delivered', gone: 'Gone', throttled: 'Throttled', refused: 'Refused', network: 'Network error' },
    networks: { timeout: 'timeout', connect: 'connection failed', other: 'network error' },
    remove: 'Remove',
    test: 'Send test notification',
    deviceGone: 'That device is no longer in the list.',
  },
  data: {
    export: 'Export settings',
    exportShort: 'Export',
    exportNote: 'Downloads a JSON file with your safe preferences.',
    exportBusy: 'Exporting\u2026',
    exported: 'Settings exported.',
    exportFailed: 'Could not export the settings.',
    import: 'Import settings',
    importShort: 'Import',
    importNote: 'Import changes safe preferences only: never workspaces, phone settings or window state.',
    importBusy: 'Importing\u2026',
    imported: 'Settings imported.',
    importInvalid: 'That file is not valid settings JSON.',
    importFailed: 'Could not import the settings; they were left as they were.',
  },
  actionFailed: {
    network: 'Could not reach the computer; nothing changed.',
    tooMany: 'The computer refused the request for too many attempts. Try again in a moment.',
    unavailable: 'Settings cannot be changed right now.',
    refused: 'The computer refused the change; settings were left as they were.',
    gone: 'That item is no longer on the computer.',
  },
}

const ES_OWN: typeof EN_OWN = {
  title: 'Ajustes',
  loading: 'Cargando ajustes\u2026',
  retry: 'Reintentar',
  reset: 'Restablecer',
  loadErrors: {
    network: 'No se pudo conectar con la computadora. Revis\u00e1 la conexi\u00f3n.',
    missing: 'Los ajustes no est\u00e1n disponibles en esta computadora.',
    refused: 'La computadora no devolvi\u00f3 los ajustes.',
  },
  sections: { appearance: 'Apariencia', language: 'Idioma', notifications: 'Notificaciones', terminal: 'Terminal', editor: 'Editor', phone: 'Tel\u00e9fono', account: 'Cuenta', data: 'Datos' },
  language: { label: 'Idioma de la app', auto: 'Autom\u00e1tico', autoNote: 'Autom\u00e1tico usa el idioma del sistema.' },
  phone: {
    pushLabel: 'Avisos push al tel\u00e9fono',
    pushOn: 'Activado: los avisos pueden llegar a este tel\u00e9fono.',
    pushOff: 'Desactivado: no se env\u00eda nada al servicio de avisos.',
    note: 'El acceso del tel\u00e9fono y el prefijo secreto siguen en la computadora.',
    devices: 'Dispositivos suscriptos',
    noDevices: 'No hay dispositivos suscriptos.',
    created: (when) => `Creado: ${when}`,
    lastPush: (when) => `\u00daltimo env\u00edo: ${when}`,
    lastResult: (what, when) => (when === '' ? `\u00daltimo resultado: ${what}` : `\u00daltimo resultado: ${what} (${when})`),
    noPushYet: 'Todav\u00eda no se envi\u00f3 ning\u00fan aviso',
    outcomes: { ok: 'Entregado', gone: 'Ya no existe', throttled: 'Limitado', refused: 'Rechazado', network: 'Error de red' },
    networks: { timeout: 'tiempo agotado', connect: 'sin conexi\u00f3n', other: 'error de red' },
    remove: 'Quitar',
    test: 'Enviar notificaci\u00f3n de prueba',
    deviceGone: 'Ese dispositivo ya no est\u00e1 en la lista.',
  },
  data: {
    export: 'Exportar ajustes',
    exportShort: 'Exportar',
    exportNote: 'Descarga un archivo JSON con tus preferencias seguras.',
    exportBusy: 'Exportando\u2026',
    exported: 'Ajustes exportados.',
    exportFailed: 'No se pudieron exportar los ajustes.',
    import: 'Importar ajustes',
    importShort: 'Importar',
    importNote: 'La importaci\u00f3n solo cambia preferencias seguras: nunca workspaces, tel\u00e9fono ni ventana.',
    importBusy: 'Importando\u2026',
    imported: 'Ajustes importados.',
    importInvalid: 'Ese archivo no es un JSON de ajustes v\u00e1lido.',
    importFailed: 'No se pudieron importar los ajustes; quedaron como estaban.',
  },
  actionFailed: {
    network: 'No se pudo conectar con la computadora; no se cambi\u00f3 nada.',
    tooMany: 'La computadora rechaz\u00f3 el pedido por demasiados intentos. Prob\u00e1 de nuevo en un momento.',
    unavailable: 'No se pueden cambiar los ajustes ahora mismo.',
    refused: 'La computadora rechaz\u00f3 el cambio; la configuraci\u00f3n qued\u00f3 como estaba.',
    gone: 'Ese elemento ya no est\u00e1 en la computadora.',
  },
}

/** The safe settings screen's words in `language`, the whole dictionary at once. */
export function settingsCopy(language: LanguageView): SettingsCopy {
  return build(language, language === 'es' ? ES_OWN : EN_OWN)
}

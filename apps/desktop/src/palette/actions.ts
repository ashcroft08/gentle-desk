import { tick } from 'svelte'
import { dispatchIntent } from '../bridge'
import type { LanguageView, ThemeView } from '../contract/bindings'
import { THEMES, themeLabelsCopy } from '../theme/themes'
import type { PaletteCopy } from './copy'
import type { PaletteActionId, PaletteActionSource } from './model'

const KEYWORDS: Record<PaletteActionId, string> = {
  'new-chat': 'new chat new session nueva sesión chat nuevo',
  'add-workspace': 'add workspace open folder añadir espacio de trabajo carpeta',
  settings: 'settings preferences ajustes preferencias configuración',
  'settings-terminal': 'terminal shell console settings preferencias consola shell',
  'settings-files': 'files editor markdown wrap tab settings archivos editor ajustes',
  'settings-data': 'data backup export import config cache settings datos respaldo exportar importar caché',
  notifications: 'notifications alerts tone sound notificaciones avisos tono sonido',
  agents: 'agents helpers agentes ayudantes',
  usage: 'usage plan subscription uso plan suscripción',
  profile: 'profile perfil',
  engram: 'engram memory memoria',
  'toggle-theme': 'theme dark light appearance tema oscuro claro apariencia',
  'language-en': 'language english idioma inglés',
  'language-es': 'language spanish español idioma',
  'toggle-sidebar': 'sidebar toggle barra lateral',
}

export type PaletteActionContext = {
  copy: PaletteCopy
  language: LanguageView
  hasChat: boolean
  newChatPath: string | null
  theme: string | undefined
}

function themeName(raw: string | undefined): ThemeView {
  return (THEMES as readonly (string | undefined)[]).includes(raw) ? (raw as ThemeView) : 'system'
}

export function nextTheme(current: string | undefined, prefersDark: boolean): ThemeView {
  const light =
    current === 'light' || ((current === 'system' || current === undefined) && !prefersDark)
  return light ? 'dark' : 'light'
}

export function toggleTheme(): void {
  const current = typeof document === 'undefined' ? undefined : document.documentElement.dataset.theme
  const prefersDark =
    typeof window !== 'undefined' &&
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-color-scheme: dark)').matches
  void dispatchIntent({ type: 'SetTheme', data: { theme: nextTheme(current, prefersDark) } })
}

/**
 * Opens Settings on one rail section (settings-improvements S2): the palette's
 * deep links all take this path, so "Terminal settings", "Files and editor" and
 * "Notifications settings" open the same way and never one of their own. The tab
 * click is the dialog's own handler - there is no second way to select a section.
 */
export async function openSettingsSection(
  section: string,
  openSettings: () => void,
): Promise<void> {
  openSettings()
  await tick()
  const tab = document.getElementById(`settings-tab-${section}`)
  if (tab instanceof HTMLElement) tab.click()
}

export async function openNotificationsPane(openSettings: () => void): Promise<void> {
  await openSettingsSection('notifications', openSettings)
}

export function buildPaletteActions(context: PaletteActionContext): PaletteActionSource[] {
  const { copy, hasChat, newChatPath } = context
  const actions: PaletteActionSource[] = []
  if (newChatPath !== null) {
    actions.push({
      id: 'new-chat',
      label: copy.newChat,
      detail: copy.newChatDetail(newChatPath),
      keywords: KEYWORDS['new-chat'],
      icon: 'plus',
    })
  }
  actions.push(
    {
      id: 'add-workspace',
      label: copy.addWorkspace,
      detail: copy.addWorkspaceDetail,
      keywords: KEYWORDS['add-workspace'],
      icon: 'folder-plus',
    },
    {
      id: 'settings',
      label: copy.settings,
      detail: copy.settingsDetail,
      keywords: KEYWORDS.settings,
      icon: 'settings',
    },
    // The three section deep links (settings-improvements S2): each opens Settings
    // on its own rail entry through the shared `openSettingsSection` helper.
    {
      id: 'settings-terminal',
      label: copy.settingsTerminal,
      detail: copy.settingsTerminalDetail,
      keywords: KEYWORDS['settings-terminal'],
      icon: 'terminal',
    },
    {
      id: 'settings-files',
      label: copy.settingsFiles,
      detail: copy.settingsFilesDetail,
      keywords: KEYWORDS['settings-files'],
      icon: 'files',
    },
    {
      id: 'settings-data',
      label: copy.settingsData,
      detail: copy.settingsDataDetail,
      keywords: KEYWORDS['settings-data'],
      icon: 'folder',
    },
    {
      id: 'notifications',
      label: copy.notifications,
      detail: copy.notificationsDetail,
      keywords: KEYWORDS.notifications,
      icon: 'bell',
    },
  )
  if (hasChat) {
    actions.push(
      {
        id: 'agents',
        label: copy.agents,
        detail: copy.agentsDetail,
        keywords: KEYWORDS.agents,
        icon: 'users',
      },
      {
        id: 'usage',
        label: copy.usage,
        detail: copy.usageDetail,
        keywords: KEYWORDS.usage,
        icon: 'gauge',
      },
      {
        id: 'profile',
        label: copy.profile,
        detail: copy.profileDetail,
        keywords: KEYWORDS.profile,
        icon: 'user',
      },
    )
  }
  const labels = themeLabelsCopy(context.language)
  const themeLabel = labels[themeName(context.theme)]
  actions.push(
    {
      id: 'engram',
      label: copy.engram,
      detail: copy.engramDetail,
      keywords: KEYWORDS.engram,
      icon: 'brain',
    },
    {
      id: 'toggle-theme',
      label: copy.toggleTheme,
      detail: copy.themeDetail(themeLabel),
      keywords: `${KEYWORDS['toggle-theme']} ${themeLabel}`,
      icon: 'theme',
    },
    {
      id: 'language-en',
      label: copy.language('English'),
      detail: copy.languageDetail,
      keywords: KEYWORDS['language-en'],
      icon: 'message-square',
    },
    {
      id: 'language-es',
      label: copy.language('Español'),
      detail: copy.languageDetail,
      keywords: KEYWORDS['language-es'],
      icon: 'message-square',
    },
    {
      id: 'toggle-sidebar',
      label: copy.toggleSidebar,
      detail: copy.toggleSidebarDetail,
      keywords: KEYWORDS['toggle-sidebar'],
      icon: 'panel-left',
    },
  )
  return actions
}

import type { LanguageView } from '../contract/bindings'
import type { PaletteItemKind } from './model'

export interface PaletteCopy {
  title: string
  quickOpenTitle: string
  close: string
  inputLabel: string
  placeholderAll: string
  placeholderFiles: (folderName: string) => string
  footerHint: string
  resultsLabel: string
  groups: Record<PaletteItemKind, string>
  loading: string
  noResults: (query: string) => string
  emptyTitle: string
  emptyHint: string
  noWorkspaceFiles: string
  noFiles: string
  newChat: string
  newChatDetail: (path: string) => string
  addWorkspace: string
  addWorkspaceDetail: string
  settings: string
  settingsDetail: string
  settingsTerminal: string
  settingsTerminalDetail: string
  settingsFiles: string
  settingsFilesDetail: string
  settingsData: string
  settingsDataDetail: string
  notifications: string
  notificationsDetail: string
  agents: string
  agentsDetail: string
  usage: string
  usageDetail: string
  profile: string
  profileDetail: string
  engram: string
  engramDetail: string
  toggleTheme: string
  themeDetail: (current: string) => string
  language: (name: string) => string
  languageDetail: string
  toggleSidebar: string
  toggleSidebarDetail: string
}

const ENGLISH: PaletteCopy = {
  title: 'Command palette',
  quickOpenTitle: 'Quick open',
  close: 'Close',
  inputLabel: 'Search commands and files',
  placeholderAll: 'Search chats, workspaces, files, and actions…',
  placeholderFiles: (folderName) =>
    folderName === '' ? 'Search workspace files…' : `Search files in ${folderName}…`,
  footerHint: '↑↓ to navigate · Enter to open · Esc to close',
  resultsLabel: 'Results',
  groups: { chat: 'Chats', workspace: 'Workspaces', file: 'Files', action: 'Actions' },
  loading: 'Loading…',
  noResults: (query) => `No results for “${query}”`,
  emptyTitle: 'Nothing to show yet',
  emptyHint: 'Type to search chats, workspaces, files, and actions.',
  noWorkspaceFiles: 'Open a chat to search its workspace files.',
  noFiles: 'This workspace has no files to search.',
  newChat: 'New chat',
  newChatDetail: (path) => `Start a new chat in ${path}`,
  addWorkspace: 'Add workspace…',
  addWorkspaceDetail: 'Choose an existing folder',
  settings: 'Open Settings',
  settingsDetail: 'Theme, language, notifications, and more',
  settingsTerminal: 'Terminal settings',
  settingsTerminalDetail: 'Shell, font, scrollback, cursor, and right-click',
  settingsFiles: 'Files and editor settings',
  settingsFilesDetail: 'Markdown view, editor font, wrap, and highlight limit',
  settingsData: 'Data and backup settings',
  settingsDataDetail: 'Config folder, export/import, and local caches',
  notifications: 'Notifications settings',
  notificationsDetail: 'Tone and system notification preferences',
  agents: 'Open Agents',
  agentsDetail: 'See the helpers of the current chat',
  usage: 'Open Usage',
  usageDetail: 'Plan and subscription usage',
  profile: 'Open Profile',
  profileDetail: 'Chat profile',
  engram: 'Open Engram memory',
  engramDetail: 'Browse stored memories',
  toggleTheme: 'Toggle theme',
  themeDetail: (current) => `Switch theme (now: ${current})`,
  language: (name) => `Language: ${name}`,
  languageDetail: 'Change the language of the app',
  toggleSidebar: 'Toggle sidebar',
  toggleSidebarDetail: 'Show or hide the workspaces sidebar',
}

const SPANISH: typeof ENGLISH = {
  title: 'Paleta de comandos',
  quickOpenTitle: 'Apertura rápida',
  close: 'Cerrar',
  inputLabel: 'Buscar comandos y archivos',
  placeholderAll: 'Busca chats, espacios de trabajo, archivos y acciones…',
  placeholderFiles: (folderName) =>
    folderName === ''
      ? 'Busca archivos del espacio de trabajo…'
      : `Busca archivos en ${folderName}…`,
  footerHint: '↑↓ para navegar · Intro para abrir · Esc para cerrar',
  resultsLabel: 'Resultados',
  groups: { chat: 'Chats', workspace: 'Espacios de trabajo', file: 'Archivos', action: 'Acciones' },
  loading: 'Cargando…',
  noResults: (query) => `Sin resultados para «${query}»`,
  emptyTitle: 'Aún no hay nada que mostrar',
  emptyHint: 'Escribe para buscar chats, espacios de trabajo, archivos y acciones.',
  noWorkspaceFiles: 'Abre un chat para buscar sus archivos.',
  noFiles: 'Este espacio de trabajo no tiene archivos que buscar.',
  newChat: 'Chat nuevo',
  newChatDetail: (path) => `Inicia un chat nuevo en ${path}`,
  addWorkspace: 'Añadir espacio de trabajo…',
  addWorkspaceDetail: 'Elige una carpeta existente',
  settings: 'Abrir Ajustes',
  settingsDetail: 'Tema, idioma, notificaciones y más',
  settingsTerminal: 'Ajustes de Terminal',
  settingsTerminalDetail: 'Shell, fuente, desplazamiento, cursor y clic derecho',
  settingsFiles: 'Ajustes de Archivos y editor',
  settingsFilesDetail: 'Vista de markdown, fuente del editor, ajuste de línea y umbral de resaltado',
  settingsData: 'Ajustes de Datos y respaldo',
  settingsDataDetail: 'Carpeta de configuración, exportar/importar y cachés locales',
  notifications: 'Ajustes de notificaciones',
  notificationsDetail: 'Preferencias de tono y aviso del sistema',
  agents: 'Abrir Agentes',
  agentsDetail: 'Mira los ayudantes del chat actual',
  usage: 'Abrir Uso',
  usageDetail: 'Uso del plan y la suscripción',
  profile: 'Abrir Perfil',
  profileDetail: 'Perfil del chat',
  engram: 'Abrir memoria de Engram',
  engramDetail: 'Explora las memorias guardadas',
  toggleTheme: 'Cambiar tema',
  themeDetail: (current) => `Cambia el tema (ahora: ${current})`,
  language: (name) => `Idioma: ${name}`,
  languageDetail: 'Cambia el idioma de la app',
  toggleSidebar: 'Mostrar u ocultar barra lateral',
  toggleSidebarDetail: 'Muestra u oculta la barra de espacios de trabajo',
}

export function paletteCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}

// The Terminal panel's own words (embedded-terminal T2), in both languages.
import type { LanguageView } from '../contract/bindings'
import type { TerminalStatus } from './terminal-model'

export interface TerminalCopy {
  label: string
  tabsLabel: string
  addTab: string
  closeTab: (title: string) => string
  tabDefault: (index: number) => string
  loading: string
  loadFailed: string
  noTabs: string
  noFolder: string
  restart: string
  status: Record<TerminalStatus, string>
  exitCode: (code: number) => string
}

const ENGLISH: TerminalCopy = {
  label: 'Terminal',
  tabsLabel: 'Terminal tabs',
  addTab: 'Add tab',
  closeTab: (title) => `Close ${title}`,
  tabDefault: (index) => `Terminal ${index}`,
  loading: 'Starting shell…',
  loadFailed: "Couldn't load the terminal",
  noTabs: 'No terminal tabs. Add a tab to open a shell in this workspace.',
  noFolder: 'Open a chat in a workspace to use the terminal.',
  restart: 'Restart',
  status: {
    starting: 'Starting',
    running: 'Running',
    exited: 'Exited',
    failed: 'Failed',
  },
  exitCode: (code) => `exit ${code}`,
}

const SPANISH: TerminalCopy = {
  label: 'Terminal',
  tabsLabel: 'Pestañas de terminal',
  addTab: 'Añadir pestaña',
  closeTab: (title) => `Cerrar ${title}`,
  tabDefault: (index) => `Terminal ${index}`,
  loading: 'Iniciando shell…',
  loadFailed: 'No se pudo cargar la terminal',
  noTabs: 'No hay pestañas de terminal. Añade una para abrir un shell en este espacio de trabajo.',
  noFolder: 'Abre un chat en un espacio de trabajo para usar la terminal.',
  restart: 'Reiniciar',
  status: {
    starting: 'Iniciando',
    running: 'En ejecución',
    exited: 'Terminado',
    failed: 'Falló',
  },
  exitCode: (code) => `salida ${code}`,
}

export function terminalCopy(language: LanguageView): TerminalCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

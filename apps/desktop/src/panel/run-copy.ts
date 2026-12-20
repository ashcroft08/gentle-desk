// The Run panel's own words (embedded-run-panel T2), in both languages.
import type { LanguageView } from '../contract/bindings'
import type { RunStatus } from './run-model'

export interface RunCopy {
  label: string
  tabsLabel: string
  addTab: string
  closeTab: (title: string) => string
  tabDefault: (index: number) => string
  commandLabel: string
  commandPlaceholder: string
  run: string
  restart: string
  stop: string
  stopAll: string
  outputLabel: string
  emptyOutput: string
  noTabs: string
  noFolder: string
  noCommand: string
  history: string
  truncated: string
  timedOut: string
  status: Record<RunStatus, string>
  exitCode: (code: number) => string
}

const ENGLISH: RunCopy = {
  label: 'Run panel',
  tabsLabel: 'Run tabs',
  addTab: 'Add tab',
  closeTab: (title) => `Close ${title}`,
  tabDefault: (index) => `Tab ${index}`,
  commandLabel: 'Command',
  commandPlaceholder: 'e.g. npm run dev',
  run: 'Run',
  restart: 'Restart',
  stop: 'Stop',
  stopAll: 'Stop all',
  outputLabel: 'Output',
  emptyOutput: 'No output yet',
  noTabs: 'No run tabs. Add a tab to run a command.',
  noFolder: 'Open a chat in a workspace to run commands.',
  noCommand: 'Type a command first.',
  history: 'History',
  truncated: 'Output truncated',
  timedOut: 'Timed out',
  status: {
    idle: 'Idle',
    running: 'Running',
    exited: 'Exited',
    failed: 'Failed',
    stopped: 'Stopped',
  },
  exitCode: (code) => `exit ${code}`,
}

const SPANISH: typeof ENGLISH = {
  label: 'Panel de comandos',
  tabsLabel: 'Pestañas de ejecución',
  addTab: 'Añadir pestaña',
  closeTab: (title) => `Cerrar ${title}`,
  tabDefault: (index) => `Pestaña ${index}`,
  commandLabel: 'Comando',
  commandPlaceholder: 'p. ej. npm run dev',
  run: 'Ejecutar',
  restart: 'Reiniciar',
  stop: 'Detener',
  stopAll: 'Detener todo',
  outputLabel: 'Salida',
  emptyOutput: 'Sin salida todavía',
  noTabs: 'No hay pestañas. Añade una para ejecutar un comando.',
  noFolder: 'Abre un chat en un espacio de trabajo para ejecutar comandos.',
  noCommand: 'Escribe primero un comando.',
  history: 'Historial',
  truncated: 'Salida recortada',
  timedOut: 'Tiempo agotado',
  status: {
    idle: 'Inactivo',
    running: 'En ejecución',
    exited: 'Terminado',
    failed: 'Falló',
    stopped: 'Detenido',
  },
  exitCode: (code) => `salida ${code}`,
}

export function runCopy(language: LanguageView): RunCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

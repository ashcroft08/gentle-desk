// The composer status row's chips and popovers (shell-rail-pickers-modal S1):
// helpers and background jobs, in both languages the app speaks.
import type { LanguageView } from '../contract/bindings'

export interface ChipsCopy {
  helpersTitle: string
  helpersActive: (count: number) => string
  helpersTotal: (count: number) => string
  openAgents: string
  noHelpers: string
  helpersChip: (running: number, total: number) => string
  jobsTitle: string
  jobsChip: (running: number, total: number) => string
  noJobs: string
  noRunningJobs: string
  stopJob: string
  jobMeta: (status: string) => string
  agentCounts: (turns: number, tools: number) => string
}

const ENGLISH: ChipsCopy = {
  helpersTitle: 'Helpers',
  helpersActive: (count) => `${count} active`,
  helpersTotal: (count) => `${count} total`,
  openAgents: 'Open Agents (Ctrl+Shift+A)',
  noHelpers: 'No helpers in this chat',
  helpersChip: (running, total) => `${running}/${total}`,
  jobsTitle: 'Background jobs',
  jobsChip: (running, total) => `${running}/${total}`,
  noJobs: 'No background jobs',
  noRunningJobs: 'No background jobs running in this chat',
  stopJob: 'Stop job',
  jobMeta: (status) => status,
  agentCounts: (turns, tools) =>
    `${turns} ${turns === 1 ? 'turn' : 'turns'} \u00b7 ${tools} ${tools === 1 ? 'tool' : 'tools'}`,
}

const SPANISH: ChipsCopy = {
  helpersTitle: 'Ayudantes',
  helpersActive: (count) => `${count} activos`,
  helpersTotal: (count) => `${count} total`,
  openAgents: 'Abrir Agentes (Ctrl+Shift+A)',
  noHelpers: 'Sin ayudantes en este chat',
  helpersChip: (running, total) => `${running}/${total}`,
  jobsTitle: 'Trabajos en segundo plano',
  jobsChip: (running, total) => `${running}/${total}`,
  noJobs: 'Sin trabajos en segundo plano',
  noRunningJobs: 'No hay trabajos en curso en este chat',
  stopJob: 'Detener trabajo',
  jobMeta: (status) => status,
  agentCounts: (turns, tools) =>
    `${turns} ${turns === 1 ? 'turno' : 'turnos'} \u00b7 ${tools} ${tools === 1 ? 'herramienta' : 'herramientas'}`,
}

export function chipsCopy(language: LanguageView): ChipsCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

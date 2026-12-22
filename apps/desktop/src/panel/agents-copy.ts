// The Agents modal's words (shell-rail-pickers-modal T4; gentle-shell-gpui's
// Agents modal): header summary, the two tabs (Agents and Activity), table
// headers, detail cards and usage rows, in both languages. Jobs live only in
// the composer's jobs popover (jobs-popover-only S1).
import type { LanguageView } from '../contract/bindings'
import type { AgentsFilter } from './agents-filter'

export interface AgentsCopy {
  title: string
  close: string
  openThread: string
  tabs: { agents: string; activity: string }
  tabsLabel: string
  summary: (
    running: number,
    waiting: number,
    queued: number,
    finished: number,
    turns: number,
    tools: number,
  ) => string
  columns: { agent: string; status: string; time: string; turns: string; tools: string }
  emptyAgents: string
  model: string
  cost: string
  time: string
  turns: string
  tools: string
  usage: string
  tokens: string
  reasoning: string
  lastStep: string
  activity: string
  activityEmpty: string
  activitySanitized: string
  activityLoading: string
  backToAgents: string
  backToAgentsAction: string
  stop: string
  closeAgents: string
  filterPrefix: string
  filterMenuLabel: string
  filters: Record<AgentsFilter, string>
  emptyFiltered: string
  unknown: string
}

const ENGLISH: AgentsCopy = {
  title: 'Agents',
  close: 'Close',
  openThread: 'Open thread',
  tabs: { agents: 'Agents', activity: 'Activity' },
  tabsLabel: 'Agents views',
  summary: (running, waiting, queued, finished, turns, tools) =>
    `${running} running \u00b7 ${waiting} waiting \u00b7 ${queued} queued \u00b7 ${finished} finished \u00b7 ${turns} turns \u00b7 ${tools} tools`,
  columns: { agent: 'Agent', status: 'Status', time: 'Time', turns: 'Turns', tools: 'Tools' },
  emptyAgents: 'No agents in this chat',
  model: 'Model',
  cost: 'Cost',
  time: 'Time',
  turns: 'Turns',
  tools: 'Tools',
  usage: 'Usage',
  tokens: 'Tokens',
  reasoning: 'Reasoning',
  lastStep: 'Last step',
  activity: 'Activity',
  activityEmpty: 'No activity reported yet.',
  activitySanitized: 'Raw text',
  activityLoading: 'Loading activity\u2026',
  backToAgents: 'Agents',
  backToAgentsAction: 'Back to agents',
  stop: 'Stop',
  closeAgents: 'Close agents',
  filterPrefix: 'Filter:',
  filterMenuLabel: 'Filter agents',
  filters: {
    all: 'All',
    running: 'Running',
    waiting: 'Waiting',
    queued: 'Queued',
    finished: 'Finished',
  },
  emptyFiltered: 'No agents match this filter',
  unknown: '\u2014',
}

const SPANISH: AgentsCopy = {
  title: 'Agentes',
  close: 'Cerrar',
  openThread: 'Abrir hilo',
  tabs: { agents: 'Agentes', activity: 'Actividad' },
  tabsLabel: 'Vistas de agentes',
  summary: (running, waiting, queued, finished, turns, tools) =>
    `${running} en curso \u00b7 ${waiting} en espera \u00b7 ${queued} en cola \u00b7 ${finished} terminado \u00b7 ${turns} turnos \u00b7 ${tools} herramientas`,
  columns: { agent: 'Agente', status: 'Estado', time: 'Tiempo', turns: 'Turnos', tools: 'Herramientas' },
  emptyAgents: 'No hay agentes en este chat',
  model: 'Modelo',
  cost: 'Costo',
  time: 'Tiempo',
  turns: 'Turnos',
  tools: 'Herramientas',
  usage: 'Uso',
  tokens: 'Tokens',
  reasoning: 'Razonamiento',
  lastStep: '\u00daltimo paso',
  activity: 'Actividad',
  activityEmpty: 'Todav\u00eda no hay actividad reportada.',
  activitySanitized: 'Texto',
  activityLoading: 'Cargando actividad\u2026',
  backToAgents: 'Agentes',
  backToAgentsAction: 'Volver a los agentes',
  stop: 'Detener',
  closeAgents: 'Cerrar agentes',
  filterPrefix: 'Filtro:',
  filterMenuLabel: 'Filtrar agentes',
  filters: {
    all: 'Todos',
    running: 'En curso',
    waiting: 'En espera',
    queued: 'En cola',
    finished: 'Terminados',
  },
  emptyFiltered: 'No hay agentes con este filtro',
  unknown: '\u2014',
}

export function agentsCopy(language: LanguageView): AgentsCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

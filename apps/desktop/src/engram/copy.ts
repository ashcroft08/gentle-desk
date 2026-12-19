// The Engram viewer's words, in both languages (0.2.0, S3/D4). One dictionary
// per language and one builder; the English column is the view's own wording,
// the Spanish column is neutral Spanish with its accents.
import type {
  EngramErrorKind,
  EngramErrorView_Serialize as EngramError,
  EngramSectionKind,
  LanguageView,
} from '../contract/bindings'

export interface EngramCopy {
  title: string
  close: string
  projects: string
  allProjects: string
  projectOption: (name: string, observations: number, sessions: number) => string
  refresh: string
  searchPlaceholder: string
  searchLabel: string
  memories: string
  loadOlder: string
  reading: string
  noProjects: string
  noObservations: string
  noMatches: string
  sessionsTitle: string
  noSessions: string
  selectObservation: string
  delete: string
  deleteProject: string
  deleteSession: string
  deleteSessionNamed: (id: string) => string
  deleteProjectTitle: (name: string) => string
  deleteProjectLine: (observations: number, prompts: number, sessions: number) => string
  deleteProjectConfirm: string
  deleteSessionTitle: (id: string) => string
  deleteSessionLine: string
  deleteSessionConfirm: string
  cancel: string
  projectDeleted: (name: string, observations: number, prompts: number, sessions: number) => string
  sessionDeleted: (id: string) => string
  sessionMeta: (startedAt: string, count: number) => string
  revisions: (count: number) => string
  sectionLabel: (kind: EngramSectionKind) => string
  errors: Record<EngramErrorKind, string>
}

const ENGLISH: EngramCopy = {
  title: 'Engram',
  close: 'Close',
  projects: 'Projects',
  allProjects: 'All projects',
  projectOption: (name, observations, sessions) =>
    `${name} (${observations} obs, ${sessions} sessions)`,
  refresh: 'Refresh',
  searchPlaceholder: 'Search memories...',
  searchLabel: 'Search memories',
  memories: 'Memories',
  loadOlder: 'Load older memories',
  reading: 'Reading Engram...',
  noProjects: 'No projects in Engram yet.',
  noObservations: 'No memories here yet.',
  noMatches: 'No memories match that search.',
  sessionsTitle: 'Sessions',
  noSessions: 'No sessions for this project.',
  selectObservation: 'Select a memory to read it.',
  delete: 'Delete',
  deleteProject: 'Delete project',
  deleteSession: 'Delete session',
  deleteSessionNamed: (id) => `Delete session ${id}`,
  deleteProjectTitle: (name) => `Delete project "${name}"?`,
  deleteProjectLine: (observations, prompts, sessions) =>
    `This permanently deletes ${observations} observations, ${prompts} prompts and ${sessions} sessions from Engram's local store. Chats and files in gentle-desk are not touched.`,
  deleteProjectConfirm: 'Delete project permanently',
  deleteSessionTitle: (id) => `Delete session "${id}"?`,
  deleteSessionLine:
    'Engram removes this session from its local store. A session that still has observations is refused. Chats and files in gentle-desk are not touched.',
  deleteSessionConfirm: 'Delete session',
  cancel: 'Cancel',
  projectDeleted: (name, observations, prompts, sessions) =>
    `Project "${name}" deleted: ${observations} observations, ${prompts} prompts, ${sessions} sessions.`,
  sessionDeleted: (id) => `Session "${id}" deleted.`,
  sessionMeta: (startedAt, count) => `${startedAt} · ${count} obs`,
  revisions: (count) => `${count} revisions`,
  sectionLabel: (kind) => {
    if (kind === 'what') return 'What'
    if (kind === 'why') return 'Why'
    if (kind === 'where') return 'Where'
    return 'Learned'
  },
  errors: {
    unreachable:
      'Engram is not reachable. Start gentle-shell or run engram serve, or check ENGRAM_URL.',
    unauthorized: 'Engram requires authorization (set ENGRAM_HTTP_TOKEN).',
    unsupported: 'The running Engram server does not serve /projects. Update Engram and restart it.',
    not_found: 'Engram did not find what the view asked for.',
    binary_missing: 'The engram command was not found. Install Engram or set ENGRAM_BIN.',
    refused: 'Nothing was deleted: confirmation was missing.',
    failed: 'The Engram request failed.',
  },
}

const SPANISH: typeof ENGLISH = {
  title: 'Engram',
  close: 'Cerrar',
  projects: 'Proyectos',
  allProjects: 'Todos los proyectos',
  projectOption: (name, observations, sessions) =>
    `${name} (${observations} obs, ${sessions} sesiones)`,
  refresh: 'Actualizar',
  searchPlaceholder: 'Buscar memorias...',
  searchLabel: 'Buscar memorias',
  memories: 'Memorias',
  loadOlder: 'Cargar memorias anteriores',
  reading: 'Leyendo Engram...',
  noProjects: 'Todavía no hay proyectos en Engram.',
  noObservations: 'Todavía no hay memorias aquí.',
  noMatches: 'Ninguna memoria coincide con la búsqueda.',
  sessionsTitle: 'Sesiones',
  noSessions: 'Este proyecto no tiene sesiones.',
  selectObservation: 'Elige una memoria para leerla.',
  delete: 'Eliminar',
  deleteProject: 'Eliminar proyecto',
  deleteSession: 'Eliminar sesión',
  deleteSessionNamed: (id) => `Eliminar sesión ${id}`,
  deleteProjectTitle: (name) => `¿Eliminar el proyecto "${name}"?`,
  deleteProjectLine: (observations, prompts, sessions) =>
    `Esto elimina de forma permanente ${observations} observaciones, ${prompts} prompts y ${sessions} sesiones del almacén local de Engram. Los chats y archivos de gentle-desk no se tocan.`,
  deleteProjectConfirm: 'Eliminar proyecto permanentemente',
  deleteSessionTitle: (id) => `¿Eliminar la sesión "${id}"?`,
  deleteSessionLine:
    'Engram elimina esta sesión de su almacén local. Se rechaza si la sesión todavía tiene observaciones. Los chats y archivos de gentle-desk no se tocan.',
  deleteSessionConfirm: 'Eliminar sesión',
  cancel: 'Cancelar',
  projectDeleted: (name, observations, prompts, sessions) =>
    `Proyecto "${name}" eliminado: ${observations} observaciones, ${prompts} prompts y ${sessions} sesiones.`,
  sessionDeleted: (id) => `Sesión "${id}" eliminada.`,
  sessionMeta: (startedAt, count) => `${startedAt} · ${count} obs`,
  revisions: (count) => `${count} revisiones`,
  sectionLabel: (kind) => {
    if (kind === 'what') return 'Qué'
    if (kind === 'why') return 'Por qué'
    if (kind === 'where') return 'Dónde'
    return 'Aprendido'
  },
  errors: {
    unreachable:
      'No se puede conectar con Engram. Inicia gentle-shell o ejecuta engram serve, o revisa ENGRAM_URL.',
    unauthorized: 'Engram pide autorización (define ENGRAM_HTTP_TOKEN).',
    unsupported:
      'El servidor de Engram en ejecución no sirve /projects. Actualiza Engram y reinícialo.',
    not_found: 'Engram no encontró lo que la vista pidió.',
    binary_missing: 'No se encontró el comando engram. Instala Engram o define ENGRAM_BIN.',
    refused: 'No se eliminó nada: faltó la confirmación.',
    failed: 'La petición a Engram falló.',
  },
}

export function engramCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}

/** The localized failure line, with Engram's or the CLI's detail when there is one. */
export function errorLine(copy: EngramCopy, error: EngramError): string {
  const base = copy.errors[error.kind]
  const detail = error.detail?.trim()
  return detail ? `${base} (${detail})` : base
}

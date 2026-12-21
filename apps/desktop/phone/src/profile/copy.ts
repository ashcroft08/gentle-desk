// The Profile tab's own words (pwa-parity S11, T13c): the read-only labels, the
// pins and store notes, and the two apply modes. Shared controls and the child
// answer notices come from the desktop's pure dictionaries where they exist.
import type {
  ChatProfilePinMarkView,
  ChatProfileStoresView,
  LanguageView,
  OrchestratorModeView,
} from '../../../src/phone/contract'
import { applyCopy, type ApplyCopy } from '../../../src/profile/apply-copy'
import { controlledCopy } from '../../../src/profile/controlled-copy'

export interface ProfileScreenCopy {
  loading: string
  refreshing: string
  refresh: string
  empty: string
  failures: Record<'network' | 'refused' | 'busy' | 'gone' | 'unavailable' | 'tooMany', string>
  sections: { thisChat: string; profiles: string; pins: string }
  bound: {
    none: string
    usingDefault: string
    defaultProfile: (name: string) => string
    fromSession: (origin: string | null) => string
    here: string
    defaultTag: string
  }
  profiles: {
    empty: string
    details: string
    agents: (names: string[]) => string
    chains: (names: string[]) => string
    agentCount: (count: number) => string
    chainCount: (count: number) => string
    modeLabel: string
    modes: Record<OrchestratorModeView, string>
    controlledLabel: string
    controlledOn: string
    controlledOff: string
  }
  pins: {
    repo: string
    local: string
    none: string
    empty: string
    noWorktree: string
    noWorktreeWhy: string
    marks: Record<ChatProfilePinMarkView, string>
    layer: (source: string) => string
  }
  stores: {
    names: Record<keyof ChatProfileStoresView, string>
    missing: (store: keyof ChatProfileStoresView) => string
  }
  unsavedNote: string
  editNote: string
  apply: ApplyCopy
  applyAction: string
  applying: string
  chooseProfile: string
  chooseMode: string
}

function summarise(names: string[], none: string, one: string, many: string): string {
  if (names.length === 0) return none
  const count = names.length === 1 ? one : `${names.length} ${many}`
  return `${count}: ${names.join(', ')}`
}

const ENGLISH: ProfileScreenCopy = {
  loading: "Reading this chat's profile…",
  refreshing: 'Refreshing…',
  refresh: 'Refresh profile',
  empty: "This chat's profile has not been read yet.",
  failures: {
    network: 'Could not reach the computer. Check the connection.',
    refused: 'The computer refused the action.',
    busy: 'Another action is already running for this chat. Try again in a moment.',
    gone: 'That chat is no longer open on the computer.',
    unavailable: 'The computer is not ready yet. Try again in a moment.',
    tooMany: 'Too many actions. Try again in a moment.',
  },
  sections: { thisChat: 'Profile in this chat', profiles: 'Profiles', pins: 'Pin' },
  bound: {
    none: 'No profile',
    usingDefault: 'Uses the default profile',
    defaultProfile: (name) => `Default profile: ${name}`,
    fromSession: (origin) =>
      origin === null
        ? "Bound from this chat's session file."
        : `Bound from this chat's session file (${origin}).`,
    here: 'In this chat',
    defaultTag: 'Default',
  },
  profiles: {
    empty: 'No profiles are defined.',
    details: 'Show details',
    agents: (names) => summarise(names, 'No agents.', '1 agent', 'agents'),
    agentCount: (count) => `${count} ${count === 1 ? 'agent' : 'agents'}`,
    chainCount: (count) => `${count} ${count === 1 ? 'chain' : 'chains'}`,
    chains: (names) =>
      summarise(
        names.map((name) => (name === '*' ? '* profile-wide' : name)),
        'No fallback chains.',
        '1 chain',
        'chains',
      ),
    modeLabel: 'Orchestrator',
    modes: { organic: 'Organic', 'full-delegation': 'Full delegation' },
    ...controlledCopy('en'),
  },
  pins: {
    repo: 'Repo',
    local: 'Local',
    none: 'none',
    empty: 'No pin for this workspace.',
    noWorktree: 'Pins need a Git workspace',
    noWorktreeWhy:
      'This chat has no working directory in a resolvable worktree, so there is no pin to read.',
    marks: { winner: 'wins here', stale: 'stale', invalid: 'invalid' },
    layer: (source) => (source === 'local' ? 'Local' : 'Repo'),
  },
  stores: {
    names: { profiles: 'profiles', fallbacks: 'fallbacks', pins: 'pins' },
    missing: (store) =>
      `The ${{ profiles: 'profiles', fallbacks: 'fallbacks', pins: 'pins' }[store]} store could not be read.`,
  },
  unsavedNote: 'Some profile settings could not be saved on the computer.',
  editNote: 'Editing profiles stays in the app on the computer.',
  apply: applyCopy('en'),
  applyAction: 'Use in this chat',
  applying: 'Applying…',
  chooseProfile: 'Choose profile',
  chooseMode: 'Choose mode',
}

const SPANISH: ProfileScreenCopy = {
  loading: 'Leyendo el perfil de este chat…',
  refreshing: 'Actualizando…',
  refresh: 'Actualizar perfil',
  empty: 'Todavía no se leyó el perfil de este chat.',
  failures: {
    network: 'No se pudo conectar con la computadora. Revisa la conexión.',
    refused: 'La computadora rechazó la operación.',
    busy: 'Ya hay una operación en curso para este chat. Prueba de nuevo en un momento.',
    gone: 'Ese chat ya no está abierto en la computadora.',
    unavailable: 'La computadora todavía no está lista. Prueba de nuevo en un momento.',
    tooMany: 'Hiciste demasiadas acciones. Prueba de nuevo en un momento.',
  },
  sections: { thisChat: 'Perfil en este chat', profiles: 'Perfiles', pins: 'Perfil fijado' },
  bound: {
    none: 'Sin perfil',
    usingDefault: 'Usa el perfil por defecto',
    defaultProfile: (name) => `Perfil por defecto: ${name}`,
    fromSession: (origin) =>
      origin === null
        ? 'Viene del archivo de sesión de este chat.'
        : `Viene del archivo de sesión de este chat (${origin}).`,
    here: 'En este chat',
    defaultTag: 'Predeterminado',
  },
  profiles: {
    empty: 'No hay perfiles definidos.',
    details: 'Ver detalle',
    agents: (names) => summarise(names, 'Sin agentes.', '1 agente', 'agentes'),
    agentCount: (count) => `${count} ${count === 1 ? 'agente' : 'agentes'}`,
    chainCount: (count) => `${count} ${count === 1 ? 'cadena' : 'cadenas'}`,
    chains: (names) =>
      summarise(
        names.map((name) => (name === '*' ? '* de todo el perfil' : name)),
        'Sin cadenas de respaldo.',
        '1 cadena',
        'cadenas',
      ),
    modeLabel: 'Orquestador',
    modes: { organic: 'Orgánico', 'full-delegation': 'Delegación completa' },
    ...controlledCopy('es'),
  },
  pins: {
    repo: 'Repositorio',
    local: 'Local',
    none: 'ninguno',
    empty: 'No hay ningún perfil fijado en este espacio de trabajo.',
    noWorktree: 'Los perfiles fijados necesitan un espacio de trabajo Git',
    noWorktreeWhy:
      'Este chat no tiene un directorio de trabajo en un worktree resoluble, así que no hay ningún perfil fijado que leer.',
    marks: { winner: 'manda aquí', stale: 'obsoleto', invalid: 'inválido' },
    layer: (source) => (source === 'local' ? 'Local' : 'Repositorio'),
  },
  stores: {
    names: { profiles: 'perfiles', fallbacks: 'cadenas', pins: 'fijados' },
    missing: (store) =>
      `No se pudo leer el almacén de ${{ profiles: 'perfiles', fallbacks: 'cadenas', pins: 'fijados' }[store]}.`,
  },
  unsavedNote: 'Algunos ajustes de perfil no se pudieron guardar en la computadora.',
  editNote: 'Para editar los perfiles, usa la app en la computadora.',
  apply: applyCopy('es'),
  applyAction: 'Aplicar en este chat',
  applying: 'Aplicando…',
  chooseProfile: 'Elegir perfil',
  chooseMode: 'Elegir modo',
}

/** The Profile tab's words in `language`, the whole dictionary at once. */
export function profileCopy(language: LanguageView): ProfileScreenCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

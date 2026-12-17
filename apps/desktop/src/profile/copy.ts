// The Profile tab's own words (profiles-editor T2c, S6). One dictionary per
// language and a builder that answers the whole object (the house pattern, D4), so
// a parametrized line stays a function and a drawn tab redraws in the same tick
// the language changes (S2). The English column is the artboard's copy where the
// artboard has it (06-profile-tab.html), kept short so Spanish fits; the Spanish
// one is the app's own neutral Spanish - no voseo, no regionalisms - and keeps its
// accents.
//
// What does NOT live here, and is drawn exactly as it arrives (D7): the profile
// names, the agent keys, the models, the efforts and the tiers. The one key the
// view INTERPRETS is `*`, whose label is ours (`profileWide`).
import type { LanguageView } from '../contract/bindings'
import { AGENT_ENGLISH, AGENT_SPANISH, type AgentCopy } from './agent-draft'
import { applyCopy, type ApplyCopy } from './apply-copy'
import { CARD_ENGLISH, CARD_SPANISH, type CardCopy } from './card-copy'
import { CONTROLLED_ENGLISH, CONTROLLED_SPANISH, type ControlledCopy } from './controlled-copy'
import { DOT } from '../helpers/copy'
import { CHAIN_ENGLISH, CHAIN_SPANISH, type ChainCopy } from './chain-copy'
import { CREATE_ENGLISH, CREATE_SPANISH, type CreateCopy } from './create-copy'
import { MANAGE_ENGLISH, MANAGE_SPANISH, type ManageCopy } from './manage-copy'
import { NEW_CHAIN_ENGLISH, NEW_CHAIN_SPANISH, type NewChainCopy } from './new-chain-copy'
import { PIN_ENGLISH, PIN_SPANISH, type PinCopy } from './pin-copy'
import { TAB_ENGLISH, TAB_SPANISH, type TabCopy } from './tab-copy'
import { DEFAULT_CHAIN, ORCHESTRATOR_ROLE, type StoreName } from './rules'

/**
 * The separator between the parts of a line: the one the house already uses
 * (U+00B7, `helpers/copy.ts`), imported so the two views cannot drift apart.
 */

/**
 * The Profile tab's own words for one language: this file's, plus the fallback
 * editor's own ([`ChainCopy`](chain-copy)) and the pin editor's
 * ([`PinCopy`](pin-copy)), spread in so a component names one object - D4's
 * whole-dictionary builder - and still fits the file lint.
 */
export interface ProfileCopy extends ChainCopy, PinCopy, AgentCopy, ManageCopy, TabCopy, ControlledCopy {
  /**
   * One card's draft and its foot (profile-management T6b, L20, L23, L24), in
   * their own module so this dictionary stays a readable read-only one.
   */
  card: CardCopy
  /** "4 agents", singular at one. */
  agentCount: (count: number) => string
  /** "2 chains", singular at one. */
  chainCount: (count: number) => string
  /** The agents table's four headings. */
  agentColumn: string
  modelColumn: string
  thinkingColumn: string
  tierColumn: string
  /** The label of the `*` chain: the profile-wide fallback, and the group it is
   * named in, which is ours because the store has no word for it. */
  profileWide: string
  chainTitle: string
  /** The block that says which pairs the used profile runs (L19), and its own
   * accessible name, because both a pair and the agents table name a model. */
  routesLabel: string
  /** The two pairs Settings > Profiles drew for a profile, worded as it worded
   * them so the two views cannot drift apart (the pane itself is gone: T2d). */
  orchestratorLabel: string
  fallbackLabel: string
  /** The profile's own orchestration mode: what `workflow.<profile>` stores, and
   * the words gentle-pi's profile editor uses for its two values. */
  modeLabel: string
  modeOrganic: string
  modeFullDelegation: string
  /**
   * The line under the switch: the mode is SAVED IN THE PROFILE, whose setting
   * every chat using it reads (L20, L22). It never claims that a live chat
   * changes its routing, which the probe of L24 did not establish.
   */
  modeNote: (name: string) => string
  /** The one short line a save that did not happen leaves: nothing was written. */
  modeNotSaved: string
  /** The terminal's other two outcomes, their scopes and their notices
   * (profiles-editor T3b, S9, L30), in their own module so this one stays a
   * readable read-only dictionary. */
  apply: ApplyCopy
  /**
   * The create action and its dialog (profile-management T1, S1, S4), in their own
   * module so this one stays a readable read-only dictionary.
   */
  create: CreateCopy
  /** The new-chain action and its dialog (profile-management T2, S3, S4), in
   * their own module for the same reason the create's are. */
  newChain: NewChainCopy
  /** The pin group's own name (state 5). */
  pinTitle: string
  /** No profile is defined at all. */
  noProfiles: string
  /** A profile that names no agents / no chains. */
  noAgents: string
  noChains: string
  /** The pin group's two layer names (state 5). */
  pinRepo: string
  pinLocal: string
  /** The three marks a layer can carry. */
  pinWinner: string
  pinStale: string
  pinInvalid: string
  /** A layer that names no profile. */
  pinNone: string
  /** A workspace that wrote no pin, which is not a failure. */
  pinsNone: string
  /** State 5's no-worktree case: the headline and its one reason line. */
  noWorktree: string
  noWorktreeWhy: string
  /** State 10: the calm headline and the line under it. */
  unavailable: string
  unavailableWhy: string
  /** The read the unavailable state offers, and nothing else. */
  tryAgain: string
  /** Before the first answer ever lands. */
  reading: string
  /** The name of each store, for the line that marks it missing. */
  stores: Record<StoreName, string>
  /** One store could not be read: the line drawn where its content would be. */
  storeMissing: (store: StoreName) => string
  /** The footer's one line: what this tab WRITES - the used profile's
   * orchestration mode (T3-mode), its fallback chains (T5), the pin of this
   * chat's worktree (T6) and the two apply outcomes (T3b) - and what it does not:
   * every other profile EDIT is still the terminal's (T2d). */
  footer: string
  /** The footer's one action (T2d, L21-L22): the terminal, where profiles ARE
   * written, and the note that keeps it honest about what it opens. */
  editInTerminal: string
  editNote: string
}

/** English: the artboard's copy, and the house's own words where it has none. */
const ENGLISH: ProfileCopy = {
  ...CHAIN_ENGLISH,
  ...CONTROLLED_ENGLISH,
  ...PIN_ENGLISH,
  ...AGENT_ENGLISH,
  ...TAB_ENGLISH,
  agentCount: (count) => (count === 1 ? '1 agent' : `${count} agents`),
  chainCount: (count) => (count === 1 ? '1 chain' : `${count} chains`),
  agentColumn: 'Agent',
  modelColumn: 'Model',
  thinkingColumn: 'Thinking',
  tierColumn: 'Tier',
  profileWide: '* profile-wide',
  chainTitle: 'Fallback chain',
  routesLabel: 'Routes',
  orchestratorLabel: 'Orchestrator',
  fallbackLabel: 'Fallback',
  modeLabel: 'Orchestrator',
  modeOrganic: 'Organic',
  modeFullDelegation: 'Full delegation',
  modeNote: (name) =>
    `It is workflow.${name}: every chat with that profile uses it. A chat already running keeps its routing.`,
  modeNotSaved: 'The mode could not be saved. Nothing was written.',
  card: CARD_ENGLISH,
  apply: applyCopy('en'),
  create: CREATE_ENGLISH,
  newChain: NEW_CHAIN_ENGLISH,
  ...MANAGE_ENGLISH,
  pinTitle: 'Pin',
  noProfiles: 'No profiles are defined.',
  noAgents: 'No agents.',
  noChains: 'No fallback chains.',
  pinRepo: 'Repo',
  pinLocal: 'Local',
  pinWinner: 'wins here',
  pinStale: 'stale',
  pinInvalid: 'invalid',
  pinNone: 'none',
  pinsNone: 'No pin for this workspace.',
  noWorktree: 'Pins need a Git workspace',
  noWorktreeWhy:
    'This chat has no working directory in a resolvable worktree, so there is no pin to read.',
  unavailable: "Could not read this chat's profile configuration.",
  unavailableWhy: "This chat's child may not be answering. Nothing was changed.",
  tryAgain: 'Try again',
  reading: "Reading this chat's profile configuration...",
  stores: { profiles: 'profiles', fallbacks: 'fallbacks', pins: 'pins' },
  storeMissing: (store) => `The ${ENGLISH.stores[store]} store could not be read.`,
  footer:
    "From this tab: a new profile, the profile's orchestration mode, its fallback chains, the pin of this chat's worktree, and applying it here or as the default.",
  editInTerminal: 'Edit in terminal',
  editNote:
    'Opens the shell: type /gentle:profiles there to edit and switch profiles - this tab creates a profile, edits the used profile\u2019s mode and chains, and applies it.',
}

/**
 * Neutral Spanish: no voseo, no regionalisms, nothing left in English. The two
 * counted lines mark the singular, which the English column does too.
 */
const SPANISH: ProfileCopy = {
  ...CHAIN_SPANISH,
  ...CONTROLLED_SPANISH,
  ...PIN_SPANISH,
  ...AGENT_SPANISH,
  ...TAB_SPANISH,
  agentCount: (count) => (count === 1 ? '1 agente' : `${count} agentes`),
  chainCount: (count) => (count === 1 ? '1 cadena' : `${count} cadenas`),
  agentColumn: 'Agente',
  modelColumn: 'Modelo',
  thinkingColumn: 'Razonamiento',
  tierColumn: 'Nivel',
  profileWide: '* de todo el perfil',
  chainTitle: 'Cadena de respaldo',
  routesLabel: 'Rutas',
  orchestratorLabel: 'Orquestador',
  // "Fallback" stays in English, as the Settings pane draws it in both languages.
  fallbackLabel: 'Fallback',
  modeLabel: 'Orquestador',
  modeOrganic: 'Organico',
  modeFullDelegation: 'Delegación completa',
  modeNote: (name) =>
    `Es workflow.${name}: lo usan todos los chats con ese perfil. El chat que ya está en marcha no cambia.`,
  modeNotSaved: 'No se pudo guardar el modo. No se escribió nada.',
  card: CARD_SPANISH,
  apply: applyCopy('es'),
  create: CREATE_SPANISH,
  newChain: NEW_CHAIN_SPANISH,
  ...MANAGE_SPANISH,
  pinTitle: 'Perfil fijado',
  noProfiles: 'No hay perfiles definidos.',
  noAgents: 'No hay agentes.',
  noChains: 'No hay cadenas de respaldo.',
  pinRepo: 'Repositorio',
  // "Local" is the same word in Spanish, so it is shared on purpose.
  pinLocal: 'Local',
  pinWinner: 'manda aquí',
  pinStale: 'obsoleto',
  pinInvalid: 'inválido',
  pinNone: 'ninguno',
  pinsNone: 'No hay ningún perfil fijado en este espacio de trabajo.',
  noWorktree: 'Los perfiles fijados necesitan un espacio de trabajo Git',
  noWorktreeWhy:
    'Este chat no tiene un directorio de trabajo en un worktree resoluble, así que no hay ningún perfil fijado que leer.',
  unavailable: 'No se pudo leer la configuración de perfiles de este chat.',
  unavailableWhy: 'Puede que el hijo de este chat no esté respondiendo. No se cambió nada.',
  tryAgain: 'Reintentar',
  reading: 'Leyendo la configuración de perfiles de este chat...',
  stores: { profiles: 'perfiles', fallbacks: 'cadenas', pins: 'fijados' },
  storeMissing: (store) => `No se pudo leer el almacén de ${SPANISH.stores[store]}.`,
  footer:
    'Desde esta pestaña: un perfil nuevo, el modo de orquestación del perfil, sus cadenas de respaldo, el perfil fijado de este espacio de trabajo, y aplicarlo aquí o como predeterminado.',
  editInTerminal: 'Editar en la terminal',
  editNote:
    'Abre la shell: escribe /gentle:profiles allí para editar y cambiar de perfil - esta pestaña crea un perfil, edita el modo y las cadenas del perfil en uso, y lo aplica.',
}

/** The tab's own words in `language`, the whole dictionary at once (D4). */
export function profileCopy(language: LanguageView): ProfileCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

/**
 * One chain's name: the store's own key, except `*`, which is OUR label for the
 * profile-wide fallback. Any other key is drawn exactly as stored (D7).
 */
export function chainName(agent: string, copy: ProfileCopy): string {
  return agent === '*' ? copy.profileWide : agent
}

/** One pin layer's name: the file it is kept in. */
export function pinLayerName(source: string, copy: ProfileCopy): string {
  return source === 'local' ? copy.pinLocal : copy.pinRepo
}

/** One layer's mark, in the tab's own words. */
export function pinMarkWord(mark: string, copy: ProfileCopy): string {
  switch (mark) {
    case 'winner':
      return copy.pinWinner
    case 'stale':
      return copy.pinStale
    default:
      return copy.pinInvalid
  }
}

/**
 * "3 agents · with fallback": what one profile holds, as the redesign's card head
 * says it (profile-management L19). A fallback is the orchestrator's own chain or
 * the profile-wide `*` one - the two keys the tab's Fallback section interprets -
 * never the other chains a file may hold.
 */
export function profileSummary(
  profile: { agents: unknown[]; chains: { agent: string }[] },
  copy: ProfileCopy,
): string {
  const hasFallback = profile.chains.some(
    (chain) => chain.agent === ORCHESTRATOR_ROLE || chain.agent === DEFAULT_CHAIN,
  )
  const fallback = hasFallback ? copy.withFallback : copy.withoutFallback
  return `${copy.agentCount(profile.agents.length)} ${DOT} ${fallback}`
}

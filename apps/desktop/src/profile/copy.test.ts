// The Profile tab's own words (profiles-editor T2c, S6): one dictionary per
// language and a builder that answers the whole object (the house pattern, D4),
// so a parametrized line stays a function and a drawn tab redraws in the same tick
// the language changes. The English column is the artboard's copy where the
// artboard has it (06-profile-tab.html) and kept short so Spanish fits; the
// Spanish one is the app's own neutral Spanish, no voseo and no regionalisms.
//
// What does NOT live here: the profile names, the agent keys, the models, the
// efforts and the tiers. They are the store's data and are drawn exactly as they
// arrive (D7); so is the `*` key, whose LABEL is ours and is `profileWide`.
import { describe, expect, it } from 'vitest'
import type { StoreName } from './rules'
import { chainName, pinLayerName, pinMarkWord, profileCopy, profileSummary } from './copy'
import { FAST, TEAM } from '../test-support/chat-profile'

/** The English words, exactly as the tab draws them. */
const ENGLISH = {
  kicker: 'This chat',
  tagDefault: 'default',
  approximation: "Approximate: this chat's session file says which profile it uses.",
  agentCount: '4 agents',
  agentCountOne: '1 agent',
  chainCount: '2 chains',
  chainCountOne: '1 chain',
  agentColumn: 'Agent',
  modelColumn: 'Model',
  thinkingColumn: 'Thinking',
  tierColumn: 'Tier',
  profileWide: '* profile-wide',
  chainTitle: 'Fallback chain',
  agentNone: 'none',
  agentModelCell: 'Model of orchestrator',
  agentThinkingCell: 'Thinking of orchestrator',
  agentClearModel: 'Clear the model',
  agentClearThinking: 'Clear the thinking',
  agentNoCatalog: 'The model catalog is not available yet.',
  agentModelSearch: 'Search models...',
  agentModelNoMatch: 'Nothing matches.',
  agentNotSaved: 'The row could not be saved. Nothing was written.',
  agentUnsafe: 'ultra is not a model or an effort gentle-pi accepts.',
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
  storeProfiles: 'profiles',
  storeFallbacks: 'fallbacks',
  storePins: 'pins',
  storeMissing: 'The pins store could not be read.',
  modeLabel: 'Orchestrator',
  modeOrganic: 'Organic',
  modeFullDelegation: 'Full delegation',
  modeNote:
    'It is workflow.team: every chat with that profile uses it. A chat already running keeps its routing.',
  modeNotSaved: 'The mode could not be saved. Nothing was written.',
  controlledLabel: 'Controlled engineering',
  controlledOff: 'Off',
  controlledOn: 'On',
  controlledNote:
    "Adds gentle-pi's per-profile prompt discipline to team: smallest root change, no unrequested machinery, verify in proportion. It applies to the primary organic session's writer and to worker/verifier children; enforcement stays in gentle-pi, not gentle-desk.",
  controlledNotSaved: 'The controlled engineering setting could not be saved. Nothing was written.',
  footer:
    "From this tab: a new profile, the profile's orchestration mode, its fallback chains, the pin of this chat's worktree, and applying it here or as the default.",
  editInTerminal: 'Edit in terminal',
  editNote:
    'Opens the shell: type /gentle:profiles there to edit and switch profiles - this tab creates a profile, edits the used profile’s mode and chains, and applies it.',
  profilesLabel: 'Profiles',
  subagentsLabel: 'Subagents',
  tagHere: 'in this chat',
  withFallback: 'with fallback',
  withoutFallback: 'no fallback',
  noModelYet: 'No model yet',
  noOrchestrator: 'This profile has no orchestrator row.',
  addFallback: 'Add fallback',
  fallbackAdd: 'Add another fallback',
  fallbackStepOne: 'Fallback',
  fallbackStepTwo: 'Fallback 2',
  fallbackModelOne: 'Model of the Fallback',
  fallbackThinkingOne: 'Thinking of the Fallback',
  actionsTip: 'Only the actions that apply to this profile are offered here.',
  useAsDefault: 'Use as default...',
  tipUseInChat:
    'This chat moves to this profile from now on. It applies what is saved: its card’s unsaved changes are not included.',
  tipMakeDefault:
    'New chats, the terminal and the rest of gentle-pi use it; open chats keep what they started with. gentle-pi asks first.',
  tipRename: 'Moves the profile, its fallback and the pin that names it. Applies nothing.',
  tipDuplicate:
    'Copies the agents with their model and thinking; it copies neither the fallback nor the mode.',
  tipDelete:
    'Asks first and names what goes; if it is the default, it asks which profile takes its place. Open chats are not touched.',
  tipOrchestrator:
    'Saved in the profile "team", the one every chat with that profile uses. Choosing here applies nothing.',
  tipFallback:
    'If the orchestrator does not answer, the Fallback is tried, then the next one, in order. gentle-pi reads it live: a saved fallback arrives without an apply.',
  tipSubagents:
    'Each subagent may hold its own model or inherit the orchestrator’s; the orchestrator is not in this table.',
  tipAddFallback:
    'Adds a fallback at the end of the order: at most 8 steps and no model twice. Edited here, saved with its own Save.',
  tipPin:
    'Pins need a Git workspace: without a resolvable worktree there is no pin to read or write. A pin belongs to the workspace, not to a profile.',
}

/** The same words in the app's neutral Spanish. */
const SPANISH = {
  kicker: 'Este chat',
  tagDefault: 'predeterminado',
  approximation: 'Aproximado: el archivo de sesión de este chat dice qué perfil usa.',
  agentCount: '4 agentes',
  agentCountOne: '1 agente',
  chainCount: '2 cadenas',
  chainCountOne: '1 cadena',
  agentColumn: 'Agente',
  modelColumn: 'Modelo',
  thinkingColumn: 'Razonamiento',
  tierColumn: 'Nivel',
  profileWide: '* de todo el perfil',
  chainTitle: 'Cadena de respaldo',
  agentNone: 'ninguno',
  agentModelCell: 'Modelo de orchestrator',
  agentThinkingCell: 'Razonamiento de orchestrator',
  agentClearModel: 'Quitar el modelo',
  agentClearThinking: 'Quitar el razonamiento',
  agentNoCatalog: 'El catálogo de modelos todavía no está disponible.',
  agentModelSearch: 'Buscar modelos...',
  agentModelNoMatch: 'No hay coincidencias.',
  agentNotSaved: 'No se pudo guardar la fila. No se escribió nada.',
  agentUnsafe: 'ultra no es un modelo ni un razonamiento que gentle-pi acepte.',
  pinTitle: 'Perfil fijado',
  noProfiles: 'No hay perfiles definidos.',
  noAgents: 'No hay agentes.',
  noChains: 'No hay cadenas de respaldo.',
  pinRepo: 'Repositorio',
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
  storeProfiles: 'perfiles',
  storeFallbacks: 'cadenas',
  storePins: 'fijados',
  storeMissing: 'No se pudo leer el almacén de fijados.',
  modeLabel: 'Orquestador',
  modeOrganic: 'Organico',
  modeFullDelegation: 'Delegación completa',
  modeNote:
    'Es workflow.team: lo usan todos los chats con ese perfil. El chat que ya está en marcha no cambia.',
  modeNotSaved: 'No se pudo guardar el modo. No se escribió nada.',
  controlledLabel: 'Ingeniería controlada',
  controlledOff: 'Apagada',
  controlledOn: 'Encendida',
  controlledNote:
    'Añade a team la disciplina de prompt por perfil de gentle-pi: cambio mínimo de raíz, sin maquinaria no pedida, verificar en proporción. Se aplica al escritor de la sesión orgánica principal y a los hijos worker/verifier; la aplicación queda en gentle-pi, no en gentle-desk.',
  controlledNotSaved: 'No se pudo guardar la ingeniería controlada. No se escribió nada.',
  footer:
    'Desde esta pestaña: un perfil nuevo, el modo de orquestación del perfil, sus cadenas de respaldo, el perfil fijado de este espacio de trabajo, y aplicarlo aquí o como predeterminado.',
  editInTerminal: 'Editar en la terminal',
  editNote:
    'Abre la shell: escribe /gentle:profiles allí para editar y cambiar de perfil - esta pestaña crea un perfil, edita el modo y las cadenas del perfil en uso, y lo aplica.',
  profilesLabel: 'Perfiles',
  subagentsLabel: 'Subagentes',
  tagHere: 'en este chat',
  withFallback: 'con fallback',
  withoutFallback: 'sin fallback',
  noModelYet: 'Todavía sin modelo',
  noOrchestrator: 'Este perfil no tiene una fila de orquestador.',
  addFallback: 'Añadir fallback',
  fallbackAdd: 'Añadir otro fallback',
  fallbackStepOne: 'Fallback',
  fallbackStepTwo: 'Fallback 2',
  fallbackModelOne: 'Modelo del Fallback',
  fallbackThinkingOne: 'Razonamiento del Fallback',
  actionsTip: 'Solo se ofrecen las acciones que aplican a este perfil.',
  useAsDefault: 'Usar como predeterminado...',
  tipUseInChat:
    'Este chat pasa a este perfil desde ahora. Aplica lo guardado: los cambios sin guardar de su tarjeta no van incluidos.',
  tipMakeDefault:
    'Lo usan los chats nuevos, la terminal y el resto de gentle-pi; los chats abiertos siguen con lo que empezaron. gentle-pi pregunta antes.',
  tipRename: 'Mueve el perfil, su fallback y el pin que lo nombra. No aplica nada.',
  tipDuplicate:
    'Copia los agentes con su modelo y razonamiento; no copia el fallback ni el modo.',
  tipDelete:
    'Pide confirmación y nombra lo que se va; si era el predeterminado, pide cuál queda en su lugar. No toca los chats abiertos.',
  tipOrchestrator:
    'Se guarda en el perfil "team", el que usan todos los chats con ese perfil. Elegir aquí no aplica nada.',
  tipFallback:
    'Si el orquestador no responde se prueba el Fallback, luego el siguiente, en orden. gentle-pi lo lee en vivo: un fallback guardado llega sin aplicar.',
  tipSubagents:
    'Cada subagente puede tener su modelo o heredar del orquestador; el orquestador no está en esta tabla.',
  tipAddFallback:
    'Añade un fallback al final del orden: como máximo 8 pasos y ningún modelo dos veces. Se edita aquí y se guarda con su propio Guardar.',
  tipPin:
    'Los perfiles fijados necesitan un espacio de trabajo Git: sin un worktree resoluble no hay pin que leer ni que escribir. Un pin pertenece al espacio de trabajo, no a un perfil.',
}

/** The one word both languages spell the same on purpose (`Local` is Spanish too). */
const SAME_IN_BOTH = new Set<keyof typeof ENGLISH>([
  'pinLocal',
  'fallbackStepOne',
  'fallbackStepTwo',
])

/** The words of one language, read the way the tab reads them. */
function words(language: 'en' | 'es'): typeof ENGLISH {
  const copy = profileCopy(language)
  return {
    kicker: copy.kicker,
    tagDefault: copy.tagDefault,
    approximation: copy.approximation,
    agentCount: copy.agentCount(4),
    agentCountOne: copy.agentCount(1),
    chainCount: copy.chainCount(2),
    chainCountOne: copy.chainCount(1),
    agentColumn: copy.agentColumn,
    modelColumn: copy.modelColumn,
    thinkingColumn: copy.thinkingColumn,
    tierColumn: copy.tierColumn,
    profileWide: copy.profileWide,
    chainTitle: copy.chainTitle,
    agentNone: copy.agentNone,
    agentModelCell: copy.agentModelCell('orchestrator'),
    agentThinkingCell: copy.agentThinkingCell('orchestrator'),
    agentClearModel: copy.agentClearModel,
    agentClearThinking: copy.agentClearThinking,
    agentNoCatalog: copy.agentNoCatalog,
    agentModelSearch: copy.agentModelSearch,
    agentModelNoMatch: copy.agentModelNoMatch,
    agentNotSaved: copy.agentNotSaved,
    agentUnsafe: copy.agentUnsafe('ultra'),
    pinTitle: copy.pinTitle,
    noProfiles: copy.noProfiles,
    noAgents: copy.noAgents,
    noChains: copy.noChains,
    pinRepo: copy.pinRepo,
    pinLocal: copy.pinLocal,
    pinWinner: copy.pinWinner,
    pinStale: copy.pinStale,
    pinInvalid: copy.pinInvalid,
    pinNone: copy.pinNone,
    pinsNone: copy.pinsNone,
    noWorktree: copy.noWorktree,
    noWorktreeWhy: copy.noWorktreeWhy,
    unavailable: copy.unavailable,
    unavailableWhy: copy.unavailableWhy,
    tryAgain: copy.tryAgain,
    reading: copy.reading,
    storeProfiles: copy.stores.profiles,
    storeFallbacks: copy.stores.fallbacks,
    storePins: copy.stores.pins,
    storeMissing: copy.storeMissing('pins'),
    modeLabel: copy.modeLabel,
    modeOrganic: copy.modeOrganic,
    modeFullDelegation: copy.modeFullDelegation,
    modeNote: copy.modeNote('team'),
    modeNotSaved: copy.modeNotSaved,
    controlledLabel: copy.controlledLabel,
    controlledOff: copy.controlledOff,
    controlledOn: copy.controlledOn,
    controlledNote: copy.controlledNote('team'),
    controlledNotSaved: copy.controlledNotSaved,
    footer: copy.footer,
    editInTerminal: copy.editInTerminal,
    editNote: copy.editNote,
    profilesLabel: copy.profilesLabel,
    subagentsLabel: copy.subagentsLabel,
    tagHere: copy.tagHere,
    withFallback: copy.withFallback,
    withoutFallback: copy.withoutFallback,
    noModelYet: copy.noModelYet,
    noOrchestrator: copy.noOrchestrator,
    addFallback: copy.addFallback,
    fallbackAdd: copy.fallbackAdd,
    fallbackStepOne: copy.fallbackStep(1),
    fallbackStepTwo: copy.fallbackStep(2),
    fallbackModelOne: copy.fallbackModel(1),
    fallbackThinkingOne: copy.fallbackThinking(1),
    actionsTip: copy.actionsTip,
    useAsDefault: copy.useAsDefault,
    tipUseInChat: copy.tipUseInChat,
    tipMakeDefault: copy.tipMakeDefault,
    tipRename: copy.tipRename,
    tipDuplicate: copy.tipDuplicate,
    tipDelete: copy.tipDelete,
    tipOrchestrator: copy.tipOrchestrator('team'),
    tipFallback: copy.tipFallback,
    tipSubagents: copy.tipSubagents,
    tipAddFallback: copy.tipAddFallback,
    tipPin: copy.tipPin,
  }
}

describe('the profile copy', () => {
  it('draws the English words the tab draws', () => {
    expect(words('en')).toEqual(ENGLISH)
  })

  it('draws Spanish for the same shape', () => {
    expect(words('es')).toEqual(SPANISH)
  })

  it('translates every word and every line: nothing is left in English', () => {
    const english = words('en')
    const spanish = words('es')

    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const key of Object.keys(english) as (keyof typeof ENGLISH)[]) {
      if (SAME_IN_BOTH.has(key)) {
        expect(spanish[key], key).toBe(english[key])
        continue
      }
      expect(spanish[key], key).not.toBe(english[key])
    }
    // Each store has its own name, so the marking line of each one differs.
    const stores: StoreName[] = ['profiles', 'fallbacks', 'pins']
    const marked = stores.map((store) => profileCopy('en').storeMissing(store))
    expect(new Set(marked).size).toBe(stores.length)
    for (const store of stores) {
      expect(profileCopy('es').storeMissing(store)).not.toBe(profileCopy('en').storeMissing(store))
    }
  })
})

describe('the labels the view adds to the store data', () => {
  it('labels the `*` chain as the profile-wide one and keeps every other key as it is', () => {
    expect(chainName('*', profileCopy('en'))).toBe('* profile-wide')
    expect(chainName('worker', profileCopy('en'))).toBe('worker')
    expect(chainName('*', profileCopy('es'))).toBe('* de todo el perfil')
  })

  it('names each pin layer and each mark', () => {
    const copy = profileCopy('en')
    expect(pinLayerName('repo', copy)).toBe('Repo')
    expect(pinLayerName('local', copy)).toBe('Local')
    expect(pinMarkWord('winner', copy)).toBe('wins here')
    expect(pinMarkWord('stale', copy)).toBe('stale')
    expect(pinMarkWord('invalid', copy)).toBe('invalid')
  })

  it('sums up one profile as its agents and whether it names a fallback', () => {
    expect(profileSummary(TEAM, profileCopy('en'))).toBe('3 agents \u00b7 with fallback')
    expect(profileSummary(FAST, profileCopy('en'))).toBe('1 agent \u00b7 no fallback')
    expect(profileSummary(FAST, profileCopy('es'))).toBe('1 agente \u00b7 sin fallback')
  })
})

// The redesigned Profile tab's own words (profile-management T6a, L15, L19,
// L21, L25, L26): the sections of a profile card, the tags, the menu's items and
// every EXPLANATION the tab draws - which the maintainer's rule turns into a
// tooltip on the control it explains ("todo texto asi que sea tooltip").
//
// It lives apart from the tab's dictionary for the same reason the create's, the
// chain's and the menu's do: one file per control keeps each one readable and
// under the house lint's 200 code lines, and `copy.ts` spreads this one into the
// single `ProfileCopy` a component names (D4).
//
// What does NOT live here: the profile names, the agent keys, the models and the
// efforts. They are the store's data, drawn as they arrive (D7).
import type { LanguageView } from '../contract/bindings'

/** One card's sections, its tags, its menu and every explanation as a tooltip. */
export interface TabCopy {
  /** The band's own label, its tag and the approximation of L25. */
  kicker: string
  tagDefault: string
  approximation: string
  /** The profiles section's own name, and the create action beside its count. */
  profilesLabel: string
  /** The subagents section's name; the orchestrator is not in that table. */
  subagentsLabel: string
  /** The quiet mark of the card this chat runs (L18). */
  tagHere: string
  /** One profile's summary: its agents, and whether it names a fallback. */
  withFallback: string
  withoutFallback: string
  /** The right header sub-line: how many fallback steps the profile configures. */
  fallbacksConfigured: (count: number) => string
  noFallbacks: string
  /** The subagents panel's quiet column note. */
  modelThinkingLabel: string
  /** The pin view's control that returns to the selected profile editor. */
  backToProfile: string
  /** A bound profile the store no longer defines. */
  missingProfile: string
  /** A state hint: the orchestrator row holds no model yet. */
  noModelYet: string
  /** A profile that records no orchestrator row at all. */
  noOrchestrator: string
  /** The action that gives a profile its first fallback (L19). */
  addFallback: string
  /** The action that appends one more step to an existing fallback. */
  fallbackAdd: string
  /** One fallback step's name: "Fallback", "Fallback 2", ... */
  fallbackStep: (index: number) => string
  /** One fallback step's two cells, for their accessible names. */
  fallbackModel: (index: number) => string
  fallbackThinking: (index: number) => string
  /** The `...` trigger's own explanation. */
  actionsTip: string
  /** The full apply that makes a profile the shared default (L22). */
  useAsDefault: string
  /** What each menu item does, in the artboard's words (L26). */
  tipUseInChat: string
  tipMakeDefault: string
  tipRename: string
  tipDuplicate: string
  tipDelete: string
  /** The orchestrator section's scope, one profile at a time. */
  tipOrchestrator: (name: string) => string
  /** What the fallback is, and that gentle-pi reads it live (L20). */
  tipFallback: string
  /** What the subagents table holds, and that the orchestrator is not in it. */
  tipSubagents: string
  /** What "Add fallback" does, on a profile that has none. */
  tipAddFallback: string
  /** The pin group's own explanation (it belongs to the workspace). */
  tipPin: string
}

/** English: short enough that the Spanish column fits the same bubbles. */
export const TAB_ENGLISH: TabCopy = {
  kicker: 'This chat',
  tagDefault: 'Default',
  approximation: "Approximate: this chat's session file says which profile it uses.",
  profilesLabel: 'Profiles',
  subagentsLabel: 'Subagents',
  tagHere: 'In this chat',
  withFallback: 'with fallback',
  withoutFallback: 'no fallback',
  fallbacksConfigured: (count) =>
    count === 1 ? '1 fallback configured' : `${count} fallbacks configured`,
  noFallbacks: 'no fallbacks',
  modelThinkingLabel: 'Model & thinking',
  backToProfile: 'Back to profile',
  missingProfile: 'This profile is not defined in the store.',
  noModelYet: 'No model yet',
  noOrchestrator: 'This profile has no orchestrator row.',
  addFallback: '+ Add fallback',
  fallbackAdd: '+ Add fallback',
  fallbackStep: (index) => (index === 1 ? 'Fallback' : `Fallback ${index}`),
  fallbackModel: (index) => `Model of the ${index === 1 ? 'Fallback' : `Fallback ${index}`}`,
  fallbackThinking: (index) =>
    `Thinking of the ${index === 1 ? 'Fallback' : `Fallback ${index}`}`,
  actionsTip: 'Only the actions that apply to this profile are offered here.',
  useAsDefault: 'Use as default...',
  tipUseInChat:
    'This chat moves to this profile from now on. It applies what is saved: its card\u2019s unsaved changes are not included.',
  tipMakeDefault:
    'New chats, the terminal and the rest of gentle-pi use it; open chats keep what they started with. gentle-pi asks first.',
  tipRename: 'Moves the profile, its fallback and the pin that names it. Applies nothing.',
  tipDuplicate:
    'Copies the agents with their model and thinking; it copies neither the fallback nor the mode.',
  tipDelete:
    'Asks first and names what goes; if it is the default, it asks which profile takes its place. Open chats are not touched.',
  tipOrchestrator: (name) =>
    `Saved in the profile "${name}", the one every chat with that profile uses. Choosing here applies nothing.`,
  tipFallback:
    'If the orchestrator does not answer, the Fallback is tried, then the next one, in order. gentle-pi reads it live: a saved fallback arrives without an apply.',
  tipSubagents:
    'Each subagent may hold its own model or inherit the orchestrator\u2019s; the orchestrator is not in this table.',
  tipAddFallback:
    'Adds a fallback at the end of the order: at most 8 steps and no model twice. Edited here, saved with its own Save.',
  tipPin:
    'Pins need a Git workspace: without a resolvable worktree there is no pin to read or write. A pin belongs to the workspace, not to a profile.',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
export const TAB_SPANISH: TabCopy = {
  kicker: 'Este chat',
  tagDefault: 'Predeterminado',
  approximation: 'Aproximado: el archivo de sesión de este chat dice qué perfil usa.',
  profilesLabel: 'Perfiles',
  subagentsLabel: 'Subagentes',
  tagHere: 'En este chat',
  withFallback: 'con fallback',
  withoutFallback: 'sin fallback',
  fallbacksConfigured: (count) =>
    count === 1 ? '1 fallback configurado' : `${count} fallbacks configurados`,
  noFallbacks: 'sin fallbacks',
  modelThinkingLabel: 'Modelo y razonamiento',
  backToProfile: 'Volver al perfil',
  missingProfile: 'Este perfil no está definido en el almacén.',
  noModelYet: 'Todavía sin modelo',
  noOrchestrator: 'Este perfil no tiene una fila de orquestador.',
  addFallback: '+ Añadir fallback',
  fallbackAdd: '+ Añadir fallback',
  fallbackStep: (index) => (index === 1 ? 'Fallback' : `Fallback ${index}`),
  fallbackModel: (index) => `Modelo del ${index === 1 ? 'Fallback' : `Fallback ${index}`}`,
  fallbackThinking: (index) =>
    `Razonamiento del ${index === 1 ? 'Fallback' : `Fallback ${index}`}`,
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
  tipOrchestrator: (name) =>
    `Se guarda en el perfil "${name}", el que usan todos los chats con ese perfil. Elegir aquí no aplica nada.`,
  tipFallback:
    'Si el orquestador no responde se prueba el Fallback, luego el siguiente, en orden. gentle-pi lo lee en vivo: un fallback guardado llega sin aplicar.',
  tipSubagents:
    'Cada subagente puede tener su modelo o heredar del orquestador; el orquestador no está en esta tabla.',
  tipAddFallback:
    'Añade un fallback al final del orden: como máximo 8 pasos y ningún modelo dos veces. Se edita aquí y se guarda con su propio Guardar.',
  tipPin:
    'Los perfiles fijados necesitan un espacio de trabajo Git: sin un worktree resoluble no hay pin que leer ni que escribir. Un pin pertenece al espacio de trabajo, no a un perfil.',
}

/** These words in `language`, the whole group at once (D4). */
export function tabCopy(language: LanguageView): TabCopy {
  return language === 'es' ? TAB_SPANISH : TAB_ENGLISH
}

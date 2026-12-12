// The Profile tab's AGENT-ROW draft rules (profiles-editor T4): what one row of
// the used profile holds while the user edits it, before anything is sent. Plain
// data, so a component draws a decision and a test pins the decision itself (the
// `chain-draft.ts` pattern).
//
// Two things the rules are the authority on:
//
// - the pair is the row's WHOLE route, not a patch. The store's `model` and
//   `thinking` are both sent on Save, so a cleared cell travels as `null` (the key
//   is removed) and an untouched one travels as the value it draws. `tier` is not
//   part of the draft at all: this slice never edits it, and the shell preserves it.
// - the validation is the READER's own (`crates/runtime/src/profiles.rs`, the
//   charset of `lib/model-routing-authority.ts:35` and the seven efforts), so the
//   page can never ask the shell for a document gentle-pi answers `invalid_data`
//   to. Nothing stricter is added: the owner stays the authority for everything
//   else.
import type { LanguageView, ModelChoiceView as Model } from '../contract/bindings'
import type { RouteChoice } from './route-filter'

/** The seven effort levels gentle-pi writes, in its own order (`THINKING_LEVELS`). */
export const THINKING_LEVELS = ['off', 'minimal', 'low', 'medium', 'high', 'xhigh', 'max'] as const

/** One level of [`THINKING_LEVELS`]. */
export type ThinkingLevel = (typeof THINKING_LEVELS)[number]

/** The characters a `provider/model` reference may carry, as the reader spells it. */
const MODEL_ID = /^[a-z0-9._~:@/+%-]+$/i

/** One row as the store holds it: either cell may be absent. */
export interface StoredRoute {
  model: string | null
  thinking: string | null
}

/** One row as the user edits it: both cells are text, and `''` is NO value. */
export interface AgentDraft {
  model: string
  thinking: string
}

/** The id one catalog choice stands for: `provider/modelId`, exactly as the chip
 * spells it. The model id may carry a `/` of its own, so the provider is not
 * recovered from the string later. */
export function modelIdOf(choice: Model): string {
  return `${choice.provider}/${choice.model_id}`
}

/**
 * The model cell's choices: the id the cell STORES, the name the cell and the
 * picker DRAW (as the chat's own picker does), and the provider as the hint. One
 * function, because the table and the new-chain dialog offer the same catalog and
 * may not spell it two ways.
 */
export function modelChoices(models: readonly Model[]): RouteChoice[] {
  return models.map((model) => ({
    value: modelIdOf(model),
    label: model.name,
    hint: model.provider,
  }))
}

/** The store's row as the editor holds it. */
export function draftOf(route: StoredRoute): AgentDraft {
  return { model: route.model ?? '', thinking: route.thinking ?? '' }
}

/** The draft as the store's row: an empty cell is NO value, never an empty string. */
export function routeOf(draft: AgentDraft): StoredRoute {
  return {
    model: draft.model === '' ? null : draft.model,
    thinking: draft.thinking === '' ? null : draft.thinking,
  }
}

/** Whether the draft still says exactly what the store holds. */
export function sameRoute(draft: AgentDraft, route: StoredRoute): boolean {
  const stored = draftOf(route)
  return draft.model === stored.model && draft.thinking === stored.thinking
}

/** The draft with its model cell set (or cleared, with `''`). */
export function withModel(draft: AgentDraft, model: string): AgentDraft {
  return { ...draft, model }
}

/** The draft with its effort cell set (or cleared, with `''`). */
export function withThinking(draft: AgentDraft, thinking: string): AgentDraft {
  return { ...draft, thinking }
}

/** Why one draft is not a route the owner would keep, or `null` when it is. */
export type AgentProblem =
  | { kind: 'unsafe-model'; model: string }
  | { kind: 'unknown-thinking'; thinking: string }

/**
 * The first rule a draft breaks, in the reader's own order: the model's
 * characters, then the effort. An EMPTY cell is no value at all and is always
 * accepted - that is how the user clears a cell.
 */
export function agentProblem(draft: AgentDraft): AgentProblem | null {
  if (draft.model !== '' && !MODEL_ID.test(draft.model)) {
    return { kind: 'unsafe-model', model: draft.model }
  }
  if (draft.thinking !== '' && !(THINKING_LEVELS as readonly string[]).includes(draft.thinking)) {
    return { kind: 'unknown-thinking', thinking: draft.thinking }
  }
  return null
}

/**
 * The agent row editor's own words (S6). They live here, beside the rules they
 * are drawn for, for the reason `chain-copy.ts` and `pin-copy.ts` live beside
 * their editors: the tab's `copy.ts` is at the house lint's 200 lines, and a
 * dictionary is exactly the file that may not be half-written. `copy.ts` spreads
 * these into the one [`ProfileCopy`](../copy) the tab draws (D4), so a component
 * still names one object and a language change still redraws the tab in one tick.
 *
 * What does NOT live here, and is drawn as it arrives (D7): the agent keys, the
 * model ids and the effort levels.
 */
export interface AgentCopy {
  /** One row's two actions, and the word for a cell that holds nothing. */
  agentSave: string
  agentCancel: string
  agentNone: string
  /** The two cells' names, by the agent the row is for. */
  agentModelCell: (agent: string) => string
  agentThinkingCell: (agent: string) => string
  /** The action that empties each cell. */
  agentClearModel: string
  agentClearThinking: string
  /** The line under a group whose model catalog has not arrived. */
  agentNoCatalog: string
  /**
   * The MODEL picker's search field and the line a search that matched nothing
   * draws (profile-management L11 a). The thinking picker has seven levels and
   * carries neither word: only one cell of a row is filterable.
   */
  agentModelSearch: string
  agentModelNoMatch: string
  /** The one short line a row write that did not happen leaves, drawn once. */
  agentNotSaved: string
  /** The line under the group: the rows live in the PROFILE, never in a chat. */
  agentNote: (name: string) => string
  /** A draft that is not a model or an effort gentle-pi writes, quoted back. */
  agentUnsafe: (value: string) => string
}

/** English: the same words the rest of the tab uses for a save. */
export const AGENT_ENGLISH: AgentCopy = {
  agentSave: 'Save',
  agentCancel: 'Cancel',
  agentNone: 'none',
  agentModelCell: (agent) => `Model of ${agent}`,
  agentThinkingCell: (agent) => `Thinking of ${agent}`,
  agentClearModel: 'Clear the model',
  agentClearThinking: 'Clear the thinking',
  agentNoCatalog: 'The model catalog is not available yet.',
  agentModelSearch: 'Search models...',
  agentModelNoMatch: 'Nothing matches.',
  agentNotSaved: 'The row could not be saved. Nothing was written.',
  agentNote: (name) =>
    `Saved in the profile "${name}", the model and thinking every chat with that profile uses.`,
  agentUnsafe: (value) => `${value} is not a model or an effort gentle-pi accepts.`,
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
export const AGENT_SPANISH: AgentCopy = {
  agentSave: 'Guardar',
  agentCancel: 'Cancelar',
  agentNone: 'ninguno',
  agentModelCell: (agent) => `Modelo de ${agent}`,
  agentThinkingCell: (agent) => `Razonamiento de ${agent}`,
  agentClearModel: 'Quitar el modelo',
  agentClearThinking: 'Quitar el razonamiento',
  agentNoCatalog: 'El catálogo de modelos todavía no está disponible.',
  agentModelSearch: 'Buscar modelos...',
  agentModelNoMatch: 'No hay coincidencias.',
  agentNotSaved: 'No se pudo guardar la fila. No se escribió nada.',
  agentNote: (name) =>
    `Se guarda en el perfil "${name}", el modelo y el razonamiento que usan todos los chats con ese perfil.`,
  agentUnsafe: (value) => `${value} no es un modelo ni un razonamiento que gentle-pi acepte.`,
}

/** The editor's words in `language`, the whole group at once (D4). */
export function agentCopy(language: LanguageView): AgentCopy {
  return language === 'es' ? AGENT_SPANISH : AGENT_ENGLISH
}

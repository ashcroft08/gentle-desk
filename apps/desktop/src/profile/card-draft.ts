// The Profile tab's ONE card draft (profile-management T6b, L20, L24): what one
// profile's card holds while the user edits it - its orchestrator, its fallback,
// every subagent row, its mode and its controlled-engineering switch - before the
// card's own Save asks the shell for anything.
//
// It is a SPARSE draft: a row, the chain and the mode are absent until the user
// touches them, and what is absent is read from the store as it arrives. That is
// what makes the draft survive a push (L18): there is nothing to re-seed, because
// the stored value is never copied into the draft, and a card is DIRTY exactly
// when its draft differs from what the store now holds - so a save that lands
// cleans the card by itself, and a failed one leaves the draft whole.
//
// Everything here is plain data, so the card draws a decision and these rules are
// pinned by `card-draft.test.ts` instead of by a click.
import type {
  ChatProfileAgentView_Serialize as Agent,
  ChatProfileChainView_Serialize as Chain,
  ChatProfileDefinitionView_Serialize as Definition,
  OrchestratorModeView,
} from '../contract/bindings'
import {
  agentProblem,
  draftOf as routeDraft,
  routeOf,
  sameRoute,
  type AgentDraft,
} from './agent-draft'
import {
  addStep,
  chainProblem,
  draftOf as stepsDraft,
  sameChain,
  stepsOf as chainSteps,
  type ChainProblem,
  type DraftStep,
} from './chain-draft'
import { ORCHESTRATOR_ROLE, fallbackChainOf } from './rules'
import type { ProfileWrite } from './write-intents'

/** What one card's draft holds: only what the user changed. */
export interface CardDraft {
  /** One entry per row the user edited, by the store's own agent key. */
  rows: Record<string, AgentDraft>
  /** The fallback steps the user edited, or `null` while they are the store's. */
  steps: DraftStep[] | null
  /** Whether a profile with no fallback is being given its first one (L19). */
  creating: boolean
  /** The mode the user picked, or `null` while it is the one the store holds. */
  mode: OrchestratorModeView | null
  /** The controlled-engineering switch the user picked, or `null` while stored. */
  controlled: boolean | null
}

/** A card nobody touched: everything is drawn from the store. */
export const NO_DRAFT: CardDraft = {
  rows: {},
  steps: null,
  creating: false,
  mode: null,
  controlled: null,
}

/** One row as the card holds it: the user's draft, else the stored route. */
export function rowOf(draft: CardDraft, row: Agent): AgentDraft {
  return draft.rows[row.agent] ?? routeDraft({ model: row.model, thinking: row.thinking })
}

/** The card's draft with one row changed, leaving every other row alone. */
export function withRow(draft: CardDraft, agent: string, next: AgentDraft): CardDraft {
  return { ...draft, rows: { ...draft.rows, [agent]: next } }
}

/** Whether one row differs from what the store holds. */
export function rowChanged(draft: CardDraft, row: Agent): boolean {
  if (draft.rows[row.agent] === undefined) return false
  return !sameRoute(rowOf(draft, row), { model: row.model, thinking: row.thinking })
}

/** The chain this card edits: the orchestrator's, else the profile-wide one. */
export function chainOf(profile: Definition): Chain | null {
  return fallbackChainOf(profile)
}

/** The fallback steps as the card draws them: the draft, else the store's chain. */
export function stepsFor(draft: CardDraft, profile: Definition): DraftStep[] {
  if (draft.steps !== null) return draft.steps
  return stepsDraft(chainOf(profile)?.steps ?? [])
}

/** The card's draft with its fallback edited. */
export function withSteps(draft: CardDraft, steps: DraftStep[]): CardDraft {
  return { ...draft, steps }
}

/** Gives a profile that records no fallback its first, empty step to fill in. */
export function beginFallback(draft: CardDraft): CardDraft {
  return { ...draft, creating: true, steps: addStep([]) }
}

/** Whether the fallback differs from the store's chain (or is being created). */
export function fallbackChanged(draft: CardDraft, profile: Definition): boolean {
  const chain = chainOf(profile)
  if (chain === null) return draft.creating && (draft.steps?.length ?? 0) > 0
  return draft.steps !== null && !sameChain(draft.steps, chain.steps)
}

/** The mode the switch draws: the draft's, else the one the store holds. */
export function modeFor(draft: CardDraft, profile: Definition): OrchestratorModeView {
  return draft.mode ?? profile.mode
}

/** The card's draft with its mode picked, which is saved with the same Save. */
export function withMode(draft: CardDraft, mode: OrchestratorModeView): CardDraft {
  return { ...draft, mode }
}

/** Whether the mode differs from the one the store holds. */
export function modeChanged(draft: CardDraft, profile: Definition): boolean {
  return draft.mode !== null && draft.mode !== profile.mode
}

/** The controlled-engineering switch the card draws: draft, else store. */
export function controlledFor(draft: CardDraft, profile: Definition): boolean {
  return draft.controlled ?? profile.controlled_engineering
}

/** The card's draft with its controlled-engineering switch picked. */
export function withControlled(draft: CardDraft, controlled: boolean): CardDraft {
  return { ...draft, controlled }
}

/** Whether the controlled-engineering switch differs from the store's. */
export function controlledChanged(draft: CardDraft, profile: Definition): boolean {
  return draft.controlled !== null && draft.controlled !== profile.controlled_engineering
}

/**
 * The count the foot draws (L20): one per changed row, one for the fallback, one
 * for the mode and one for controlled engineering - the members of THIS card,
 * never a section's own flag.
 */
export function changeCount(draft: CardDraft, profile: Definition): number {
  let count = profile.agents.filter((row) => rowChanged(draft, row)).length
  if (fallbackChanged(draft, profile)) count += 1
  if (modeChanged(draft, profile)) count += 1
  if (controlledChanged(draft, profile)) count += 1
  return count
}

/** The fallback draft's first broken rule, or `null` when the owner would keep it. */
export function fallbackProblem(draft: CardDraft, profile: Definition): ChainProblem | null {
  const chain = chainOf(profile)
  if (chain === null && !draft.creating) return null
  if (draft.steps === null) return null
  return chainProblem(draft.steps)
}

/**
 * Whether the owner would keep every changed member of this card. A draft it
 * would refuse keeps Save disabled, so a document gentle-pi answers
 * `invalid_data` to is never asked for (S4, S9).
 */
export function writable(draft: CardDraft, profile: Definition): boolean {
  const unsafeRow = profile.agents.some(
    (row) => rowChanged(draft, row) && agentProblem(rowOf(draft, row)) !== null,
  )
  return !unsafeRow && fallbackProblem(draft, profile) === null
}

/**
 * The writes one Save sends, in the order T3 fixed: the `profiles` document
 * first - each changed row, then the mode - and the orchestrator's fallback chain
 * after it. A profile the store records no fallback for gets the `orchestrator`
 * one created (L19), never a key the page invented.
 */
export function writesOf(draft: CardDraft, profile: Definition): ProfileWrite[] {
  const writes: ProfileWrite[] = []
  for (const row of profile.agents) {
    if (!rowChanged(draft, row)) continue
    writes.push({ kind: 'agent', agent: row.agent, route: routeOf(rowOf(draft, row)) })
  }
  if (modeChanged(draft, profile)) writes.push({ kind: 'mode', mode: modeFor(draft, profile) })
  if (controlledChanged(draft, profile)) {
    writes.push({ kind: 'controlled', controlled_engineering: controlledFor(draft, profile) })
  }
  const chain = chainOf(profile)
  if (chain !== null) {
    if (fallbackChanged(draft, profile)) {
      writes.push({ kind: 'chain', agent: chain.agent, steps: chainSteps(draft.steps ?? []) })
    }
  } else if (fallbackChanged(draft, profile)) {
    writes.push({ kind: 'new-chain', key: ORCHESTRATOR_ROLE, steps: chainSteps(draft.steps ?? []) })
  }
  return writes
}

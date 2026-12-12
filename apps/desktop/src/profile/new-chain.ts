// The Profile tab's NEW-CHAIN rules (profile-management T2, S3, S4): which keys
// the dialog may offer, and when its one step is a chain the owner would keep.
// Plain data, so a component draws a decision and a test pins the decision itself
// (the `chain-draft.ts` pattern).
//
// A chain key is `*` (the profile-wide chain) or an agent the PROFILE records, and
// a key that already holds a chain is never offered for creation: that chain is
// the EDITOR's (`ChainEditor.svelte`), and replacing it is not what this dialog
// does. The store's own name for the wide key is `*`; the tab's label for it is
// `chainName` in `copy.ts`, which is why this module never spells a word.
//
// The STEPS are the owner's own rules too (1..=8, no model twice, never empty),
// but the dialog builds exactly ONE step, so the only rule it can break is a step
// with no model. The rest is `chain-draft.ts`'s, once the chain exists.

/** The `*` key: the profile-wide chain, as the store itself spells it. */
export const WIDE_KEY = '*'

/** One key the dialog offers, and whether a chain already holds it. */
export interface KeyChoice {
  key: string
  taken: boolean
}

/**
 * The keys the dialog offers, in the store's own order: `*` first, then every
 * agent the profile records. A key another chain already holds is offered as
 * TAKEN, so the user sees why it cannot be picked instead of wondering.
 */
export function keyChoices(
  agents: readonly string[],
  taken: readonly string[],
): KeyChoice[] {
  return [WIDE_KEY, ...agents].map((key) => ({ key, taken: taken.includes(key) }))
}

/** Why the dialog cannot be saved yet, or `null` when it can. */
export type NewChainProblem =
  | { kind: 'no-key' }
  | { kind: 'taken'; key: string }
  | { kind: 'no-model' }

/**
 * The first rule the dialog breaks, in the order the user meets them: a chosen key
 * that is free, then a step with a model. `key` is `null` while nothing is chosen,
 * which is the case where EVERY key already holds a chain - the honest reason is
 * then that one of them is taken, not that the user failed to choose.
 */
export function newChainProblem(
  key: string | null,
  model: string,
  choices: readonly KeyChoice[],
): NewChainProblem | null {
  if (key === null) {
    const held = choices.find((choice) => choice.taken)
    return held === undefined ? { kind: 'no-key' } : { kind: 'taken', key: held.key }
  }
  if (choices.some((choice) => choice.key === key && choice.taken)) {
    return { kind: 'taken', key }
  }
  if (model.trim() === '') return { kind: 'no-model' }
  return null
}

/** The first key that is free, or `null` when every one is taken. */
export function firstFreeKey(choices: readonly KeyChoice[]): string | null {
  return choices.find((choice) => !choice.taken)?.key ?? null
}

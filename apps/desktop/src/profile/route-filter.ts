// The ROUTE picker's pure rules (profile-management L11 a): which of a cell's
// choices the typed search keeps, and where the highlighted row stands once the
// list has shrunk under it. Plain functions, so the component draws a decision
// and a test pins the decision itself (the `chain-draft.ts` pattern).
//
// The search looks at BOTH halves of a choice: the model id the cell stores and
// the provider hint drawn beside it, case-insensitively, as a substring. Typing
// `glm`, `deepseek` or `commandcode` narrows the list, and so does `anthropic`.
//
// MOVING CLAMPS, it does not wrap (the composer's own pill does the same): the
// highlighted row stops at the first and the last of the filtered list, so
// holding ArrowDown never jumps from the end back to the top.
export interface RouteChoice {
  /** The value the cell stores when this choice is picked. */
  value: string
  /** The provider drawn beside it, which the search reads too. */
  hint?: string
}

/** The choices whose value or hint contains `query`, in the order given. */
export function filterChoices(choices: readonly RouteChoice[], query: string): RouteChoice[] {
  const needle = query.trim().toLowerCase()
  if (needle === '') return [...choices]
  return choices.filter(
    (choice) =>
      choice.value.toLowerCase().includes(needle) ||
      (choice.hint ?? '').toLowerCase().includes(needle),
  )
}

/**
 * The highlighted row as an index into the VISIBLE list, or `-1` when it is
 * empty: the filter can shrink the list under a row the user had moved to.
 */
export function activeAt(visible: readonly RouteChoice[], at: number): number {
  if (visible.length === 0) return -1
  return Math.min(Math.max(at, 0), visible.length - 1)
}

/** The highlighted row after one arrow press, clamped at both ends of the list. */
export function moveActive(visible: readonly RouteChoice[], at: number, step: number): number {
  const current = activeAt(visible, at)
  if (current < 0) return -1
  return Math.min(Math.max(current + step, 0), visible.length - 1)
}

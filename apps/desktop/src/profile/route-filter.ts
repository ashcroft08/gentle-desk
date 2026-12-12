// The ROUTE picker's pure rules (profile-management L11 a): what one choice DRAWS,
// which of a cell's choices the typed search keeps, and where the highlighted row
// stands once the list has shrunk under it. Plain functions, so the component
// draws a decision and a test pins the decision itself (the `chain-draft.ts`
// pattern).
//
// A model cell draws what the chat's own picker draws (the maintainer's request):
// the catalog's display NAME, with the provider as the hint beside it, never the
// raw `provider/model_id` it stores. A choice the catalog gave no name for - or a
// cell whose stored id the catalog does not hold at all, as a provider whose auth
// did not resolve - falls back to the id: the value is what there is to draw, and
// a blank cell would hide a row that does have a model.
//
// The search looks at every half of a choice: the name it draws, the id the cell
// stores, and the provider hint, case-insensitively, as a substring. Typing
// `opus`, `sonnet-5-5` or `claude-bridge` all find a model.
//
// MOVING CLAMPS, it does not wrap (the composer's own pill does the same): the
// highlighted row stops at the first and the last of the filtered list, so
// holding ArrowDown never jumps from the end back to the top.
export interface RouteChoice {
  /** The value the cell stores when this choice is picked. */
  value: string
  /** The catalog's display name for it; empty or absent when it has none. */
  label?: string
  /** The provider drawn beside it, which the search reads too. */
  hint?: string
}

/** What one choice draws: the catalog's name, or the id when the name is empty. */
export function choiceLabel(choice: RouteChoice): string {
  const name = (choice.label ?? '').trim()
  return name === '' ? choice.value : name
}

/**
 * What a CLOSED cell draws for `value`: the catalog's name for the id it holds,
 * or the id itself when the catalog does not hold it.
 */
export function labelOf(choices: readonly RouteChoice[], value: string): string {
  const found = choices.find((choice) => choice.value === value)
  return found === undefined ? value : choiceLabel(found)
}

/** The choices whose name, value or hint contains `query`, in the order given. */
export function filterChoices(choices: readonly RouteChoice[], query: string): RouteChoice[] {
  const needle = query.trim().toLowerCase()
  if (needle === '') return [...choices]
  return choices.filter(
    (choice) =>
      choice.value.toLowerCase().includes(needle) ||
      choiceLabel(choice).toLowerCase().includes(needle) ||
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

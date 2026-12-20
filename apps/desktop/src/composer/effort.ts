// The thinking-effort levels as plain data (shell-rail-pickers-modal S1): the
// child's wire names in their canonical order, filtered to what the current
// model offers, so the picker's slider walks the exact levels the session can
// really use.
export const EFFORT_ORDER = [
  'off',
  'minimal',
  'low',
  'medium',
  'high',
  'xhigh',
  'max',
] as const

/** The levels `available` offers, in canonical order; unknown names stay last
 * in the order the child sent them and are shown raw. */
export function orderedLevels(available: readonly string[]): string[] {
  const seen = new Set<string>()
  const known: string[] = []
  for (const level of EFFORT_ORDER) {
    if (available.includes(level)) {
      known.push(level)
      seen.add(level)
    }
  }
  const unknown: string[] = []
  for (const level of available) {
    if (!seen.has(level)) {
      unknown.push(level)
      seen.add(level)
    }
  }
  return [...known, ...unknown]
}

/** The index of `value` in `levels`, clamped to a valid stop. */
export function levelIndex(levels: readonly string[], value: string | null): number {
  if (levels.length === 0) return 0
  const found = value === null ? -1 : levels.indexOf(value)
  return found < 0 ? 0 : found
}

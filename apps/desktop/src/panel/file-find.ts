// The pure in-file find model (file-drawer-tabs T2): literal case-insensitive
// matches, cycling, line lookup and the text slices the preview renders.
export type FindMatch = { start: number; end: number }

export type TextPart = {
  key: string
  text: string
  hit: boolean
  active: boolean
  index: number | null
}

function escaped(query: string): string {
  return query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

/** Every non-overlapping, case-insensitive literal match of `query` in `text`. */
export function findMatches(text: string, query: string): FindMatch[] {
  if (query === '') return []
  const pattern = new RegExp(escaped(query), 'gi')
  const matches: FindMatch[] = []
  let found = pattern.exec(text)
  while (found !== null) {
    matches.push({ start: found.index, end: found.index + found[0].length })
    if (found[0].length === 0) pattern.lastIndex += 1
    found = pattern.exec(text)
  }
  return matches
}

/** The next/previous match index, wrapping; `-1` when there is none. */
export function cycleMatch(current: number, count: number, step: number): number {
  if (count <= 0) return -1
  const from = current < 0 ? (step >= 0 ? -1 : 0) : current
  return (((from + step) % count) + count) % count
}

/** The 1-based line containing `offset`. */
export function lineOfOffset(text: string, offset: number): number {
  const end = Math.max(0, Math.min(offset, text.length))
  let line = 1
  for (let index = 0; index < end; index += 1) {
    if (text.charCodeAt(index) === 10) line += 1
  }
  return line
}

/** The text slices of `[rangeStart, rangeEnd)` with matches marked. */
export function partsForRange(
  text: string,
  matches: readonly FindMatch[],
  active: number,
  rangeStart: number,
  rangeEnd: number,
): TextPart[] {
  const start = Math.max(0, Math.min(rangeStart, text.length))
  const end = Math.max(start, Math.min(rangeEnd, text.length))
  if (end === start) return []
  const parts: TextPart[] = []
  let cursor = start
  const pushText = (from: number, to: number) => {
    if (to <= from) return
    parts.push({
      key: `${from}:${to}:text`,
      text: text.slice(from, to),
      hit: false,
      active: false,
      index: null,
    })
  }
  for (let index = 0; index < matches.length; index += 1) {
    const match = matches[index]
    if (match.end <= start) continue
    if (match.start >= end) break
    const hitStart = Math.max(match.start, start)
    const hitEnd = Math.min(match.end, end)
    if (hitEnd <= cursor) continue
    pushText(cursor, hitStart)
    parts.push({
      key: `${hitStart}:${hitEnd}:hit`,
      text: text.slice(hitStart, hitEnd),
      hit: true,
      active: index === active,
      index,
    })
    cursor = hitEnd
  }
  pushText(cursor, end)
  return parts
}

// Reconciles a draft after a text edit (S1 follow-up): an image marker is a
// single unit, so deleting or editing any part of `[img#N]` detaches image N
// and removes the damaged marker remnant (and renumbers later images).
// Markers that were already absent before the edit are left alone, keeping
// restored drafts and literal text untouched.

export function markerOf(n: number): string {
  return `[img#${n}]`
}

export type MarkerEditResult = {
  text: string
  /** 1-based positions of the images to detach, in image order. */
  removed: number[]
}

function preserveRanges(text: string, ranges: [number, number][]): string {
  if (ranges.length === 0) return text
  const sorted = [...ranges].sort((a, b) => a[0] - b[0])
  const merged: [number, number][] = []
  for (const [rawStart, rawEnd] of sorted) {
    const start = Math.min(Math.max(rawStart, 0), text.length)
    const end = Math.min(Math.max(rawEnd, start), text.length)
    if (end <= start) continue
    const last = merged[merged.length - 1]
    if (last !== undefined && start <= last[1]) last[1] = Math.max(last[1], end)
    else merged.push([start, end])
  }
  let out = ''
  let at = 0
  for (const [start, end] of merged) {
    out += text.slice(at, start)
    at = end
  }
  return out + text.slice(at)
}

function occurrenceIn(
  previous: string,
  token: string,
  prefix: number,
  oldEnd: number,
): { start: number; end: number } | null {
  let from = 0
  while (from <= previous.length) {
    const start = previous.indexOf(token, from)
    if (start < 0) return null
    const end = start + token.length
    const insertion = prefix === oldEnd
    const touches = insertion
      ? start < prefix && prefix < end
      : start < oldEnd && end > prefix
    if (touches) return { start, end }
    from = start + 1
  }
  return null
}

export function reconcileEditedMarkers(
  previous: string,
  next: string,
  count: number,
): MarkerEditResult {
  if (previous === next || count <= 0) return { text: next, removed: [] }
  const maxPrefix = Math.min(previous.length, next.length)
  let prefix = 0
  while (prefix < maxPrefix && previous[prefix] === next[prefix]) prefix++
  const maxSuffix = Math.min(previous.length - prefix, next.length - prefix)
  let suffix = 0
  while (
    suffix < maxSuffix &&
    previous[previous.length - 1 - suffix] === next[next.length - 1 - suffix]
  ) {
    suffix++
  }
  const oldEnd = previous.length - suffix
  const delta = next.length - previous.length
  const ranges: [number, number][] = []
  const removed: number[] = []
  for (let n = 1; n <= count; n++) {
    const token = markerOf(n)
    if (!previous.includes(token) || next.includes(token)) continue
    const span = occurrenceIn(previous, token, prefix, oldEnd)
    if (span === null) continue
    removed.push(n)
    const { start, end } = span
    if (prefix >= start && oldEnd <= end) {
      // The edit lies inside the marker: drop the whole token and anything
      // typed over it. A pure insertion inside the token lands here too.
      ranges.push([start, next.length - (previous.length - end)])
    } else if (prefix < start && oldEnd <= end) {
      // The edit began before the marker and bit into it: strip the surviving
      // tail of the marker, keeping the text the person typed.
      if (oldEnd > start) ranges.push([oldEnd + delta, end + delta])
    } else if (prefix >= start && oldEnd > end) {
      // The edit began inside the marker and went past it: strip the surviving
      // head of the marker.
      if (prefix < end) ranges.push([start, prefix])
    }
  }
  if (removed.length === 0) return { text: next, removed }
  let text = preserveRanges(next, ranges)
  const removedSet = new Set(removed)
  const mapping = new Map<number, number>()
  let nextIndex = 0
  for (let n = 1; n <= count; n++) {
    if (!removedSet.has(n)) mapping.set(n, ++nextIndex)
  }
  text = text.replace(/\[img#([1-9]\d*)\]/g, (match, digits: string) => {
    const value = Number(digits)
    if (value > count) return match
    if (removedSet.has(value)) return ''
    const mapped = mapping.get(value)
    return mapped === undefined ? match : markerOf(mapped)
  })
  return { text, removed }
}

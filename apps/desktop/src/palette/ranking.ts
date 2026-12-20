export function normalizeText(text: string): string {
  return text.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim()
}

function startsWord(text: string, query: string): boolean {
  for (let at = text.indexOf(query); at >= 0; at = text.indexOf(query, at + 1)) {
    if (at === 0 || !/[a-z0-9]/i.test(text[at - 1] ?? '')) return true
  }
  return false
}

export function rankNormalized(query: string, raw: string): number | null {
  const text = normalizeText(raw)
  if (text === query) return 0
  if (text.startsWith(query)) return 1
  if (startsWord(text, query)) return 2
  if (text.includes(query)) return 3
  return null
}

export function scoreMatch(query: string, text: string): number | null {
  const normalized = normalizeText(query)
  if (normalized === '') return 0
  return rankNormalized(normalized, text)
}

export function bestScore(
  query: string,
  parts: { text: string; penalty: number }[],
): number | null {
  let best: number | null = null
  for (const part of parts) {
    if (part.text === '') continue
    const rank = rankNormalized(query, part.text)
    if (rank === null) continue
    const score = rank + part.penalty
    if (best === null || score < best) best = score
  }
  return best
}

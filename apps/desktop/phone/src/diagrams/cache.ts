// The phone diagram card's bounded client cache (pwa-parity S12, T14): one SVG
// per theme and source, so repeated blocks and theme toggles do not re-post.

import type { DiagramTheme } from './theme'

/** The most renders kept in the client cache; older ones re-post on demand. */
export const DIAGRAM_CACHE_MAX_ENTRIES = 16

const cache = new Map<string, string>()

function keyOf(theme: DiagramTheme, source: string): string {
  return `${theme}\u0000${source}`
}

/** The cached SVG for one theme and source, if any (refreshing its LRU place). */
export function cachedDiagram(theme: DiagramTheme, source: string): string | undefined {
  const key = keyOf(theme, source)
  const svg = cache.get(key)
  if (svg === undefined) return undefined
  cache.delete(key)
  cache.set(key, svg)
  return svg
}

/** Remembers one successful render, evicting the oldest past the bound. */
export function rememberDiagram(theme: DiagramTheme, source: string, svg: string): void {
  const key = keyOf(theme, source)
  cache.delete(key)
  cache.set(key, svg)
  while (cache.size > DIAGRAM_CACHE_MAX_ENTRIES) {
    const oldest = cache.keys().next().value as string | undefined
    if (oldest === undefined) break
    cache.delete(oldest)
  }
}

/** Forgets every cached render (tests). */
export function clearDiagramCache(): void {
  cache.clear()
}

/** How many renders the cache holds (tests). */
export function diagramCacheStats(): { entries: number } {
  return { entries: cache.size }
}

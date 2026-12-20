// Rendering D2 diagrams in the window (odd/tasks/diagram-tool.md, S2): D2.js runs
// its WASM compiler in a worker bundled with the package, so nothing is installed
// on the machine and nothing is fetched from the network.
//
// One D2 instance is kept for the whole run (the package asks callers to reuse it
// and dispose only when done), renders are cached by source + theme so streamed
// markdown or a re-open never compiles the same diagram twice, and a compiler
// error comes back as data (`{ error }`) so the caller draws it beside the source
// instead of throwing inside a message.

import type { D2 } from '@d2lang/d2'

/** What one render produced: the SVG, or the compiler's refusal. */
export type DiagramRender = { svg: string; error?: never } | { svg?: never; error: string }

/** The two appearances a diagram can be drawn in. */
export type DiagramTheme = 'light' | 'dark'

/**
 * The diagram theme for the window's own theme attribute and the machine's
 * `prefers-color-scheme`: the explicit `light` theme is light, `system` follows
 * the media query, and every other theme (dark and the four custom dark ones)
 * draws the dark diagram.
 */
export function diagramThemeOf(attr: string | null | undefined, prefersDark: boolean): DiagramTheme {
  if (attr === 'light') return 'light'
  if (attr === 'system') return prefersDark ? 'dark' : 'light'
  return 'dark'
}

/** The window's current diagram theme, read from the root `data-theme` attribute. */
export function currentDiagramTheme(): DiagramTheme {
  if (typeof document === 'undefined') return 'light'
  const attr = document.documentElement.getAttribute('data-theme')
  const prefersDark =
    typeof matchMedia === 'function' && matchMedia('(prefers-color-scheme: dark)').matches
  return diagramThemeOf(attr, prefersDark)
}

/** D2 theme IDs: 0 is the light default, 200 the dark (Dark Mauve) one. */
const THEME_ID: Record<DiagramTheme, number> = { light: 0, dark: 200 }

/** A small stable hash of the source, used as the SVG salt so ids do not collide. */
export function diagramSalt(source: string): string {
  let hash = 2166136261
  for (let index = 0; index < source.length; index += 1) {
    hash ^= source.charCodeAt(index)
    hash = Math.imul(hash, 16777619)
  }
  return (hash >>> 0).toString(36)
}

/** The compile options every diagram is rendered with. */
export function diagramOptions(source: string, theme: DiagramTheme) {
  return {
    themeID: THEME_ID[theme],
    noXMLTag: true,
    pad: 24,
    center: true,
    salt: diagramSalt(source),
    description: 'D2 diagram',
  }
}

let engine: D2 | null = null
let loading: Promise<D2> | null = null
const cache = new Map<string, Promise<DiagramRender>>()

/** The most renders kept in the LRU cache; older ones recompile on demand. */
export const D2_CACHE_MAX_ENTRIES = 32

// D2.js carries the WASM compiler (~5.8 MB): it loads on the first diagram, not
// when the window starts, so a chat with no diagrams pays nothing for it.
async function compiler(): Promise<D2> {
  if (engine !== null) return engine
  if (loading === null) {
    loading = import('@d2lang/d2').then(({ D2 }) => {
      engine = new D2()
      return engine
    })
  }
  try {
    return await loading
  } catch (error) {
    loading = null
    throw error
  }
}

function messageOf(error: unknown): string {
  const text = error instanceof Error ? error.message : String(error)
  return text.trim() === '' ? 'the diagram could not be rendered' : text
}

/**
 * Renders `source` to an inline SVG in `theme`. The same source and theme is
 * compiled once; the promise is shared and the answer is kept for the run.
 */
export function renderD2(source: string, theme: DiagramTheme = currentDiagramTheme()): Promise<DiagramRender> {
  const key = `${theme}\u0000${source}`
  const held = cache.get(key)
  if (held !== undefined) {
    cache.delete(key)
    cache.set(key, held)
    return held
  }
  const pending = compiler()
    .then((d2) => d2.renderSVG(source, diagramOptions(source, theme)))
    .then((svg): DiagramRender => ({ svg }))
    .catch((error: unknown): DiagramRender => ({ error: messageOf(error) }))
  cache.set(key, pending)
  while (cache.size > D2_CACHE_MAX_ENTRIES) {
    const oldest = cache.keys().next().value as string | undefined
    if (oldest === undefined) break
    cache.delete(oldest)
  }
  return pending
}

/** Forgets every cached render (tests, or a forced recompile). */
export function clearDiagramCache(): void {
  cache.clear()
}

/** How many renders the cache holds. */
export function diagramCacheStats(): { entries: number } {
  return { entries: cache.size }
}

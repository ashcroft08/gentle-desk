// The phone diagram card's tiny local look helpers (pwa-parity S12, T14): the
// desktop renderer's light/dark rule copied here so importing it never pulls
// the D2 WASM compiler into the phone bundle, plus the document's copy language.

import type { LanguageView } from '../../../src/phone/contract'

/** The two appearances a diagram can be drawn in. */
export type DiagramTheme = 'light' | 'dark'

/**
 * The diagram theme for the window's theme attribute and the machine's
 * `prefers-color-scheme`: explicit `light` is light, `system` follows the media
 * query, and every other theme (dark and the custom dark ones) is dark.
 */
export function diagramThemeOf(attr: string | null | undefined, prefersDark: boolean): DiagramTheme {
  if (attr === 'light') return 'light'
  if (attr === 'system') return prefersDark ? 'dark' : 'light'
  return 'dark'
}

/** The page's current diagram theme, from the root `data-theme` attribute. */
export function currentDiagramTheme(): DiagramTheme {
  if (typeof document === 'undefined') return 'light'
  const attr = document.documentElement.getAttribute('data-theme')
  const prefersDark =
    typeof matchMedia === 'function' && matchMedia('(prefers-color-scheme: dark)').matches
  return diagramThemeOf(attr, prefersDark)
}

/** The document's copy language, with English as the fallback (look.svelte.ts
 *  writes `document.documentElement.lang` from the app's language). */
export function currentDocumentLanguage(): LanguageView {
  if (typeof document === 'undefined') return 'en'
  const lang = document.documentElement.lang.toLowerCase()
  return lang.startsWith('es') ? 'es' : 'en'
}

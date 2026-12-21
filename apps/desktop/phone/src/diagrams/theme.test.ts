// The phone diagram card's local theme rule (pwa-parity S12, T14): copied from
// the desktop renderer's rule without importing its D2 WASM compiler.

import { afterEach, describe, expect, it } from 'vitest'
import { currentDocumentLanguage, diagramThemeOf } from './theme'

afterEach(() => {
  document.documentElement.lang = ''
})

describe('the diagram theme rule', () => {
  it('maps explicit light, system preference and every dark theme like the desktop', () => {
    expect(diagramThemeOf('light', false)).toBe('light')
    expect(diagramThemeOf('light', true)).toBe('light')
    expect(diagramThemeOf('system', false)).toBe('light')
    expect(diagramThemeOf('system', true)).toBe('dark')
    expect(diagramThemeOf('dark', false)).toBe('dark')
    expect(diagramThemeOf('Gentleman-Cute', false)).toBe('dark')
    expect(diagramThemeOf(null, false)).toBe('dark')
    expect(diagramThemeOf(undefined, true)).toBe('dark')
  })
})

describe('the diagram copy language', () => {
  it('reads the document language and falls back to English', () => {
    document.documentElement.lang = 'es'
    expect(currentDocumentLanguage()).toBe('es')
    document.documentElement.lang = 'es-AR'
    expect(currentDocumentLanguage()).toBe('es')
    document.documentElement.lang = 'en-GB'
    expect(currentDocumentLanguage()).toBe('en')
    document.documentElement.lang = 'fr'
    expect(currentDocumentLanguage()).toBe('en')
    document.documentElement.lang = ''
    expect(currentDocumentLanguage()).toBe('en')
  })
})

// The D2 renderer seam (odd/tasks/diagram-tool.md, S2): theme mapping, options,
// one cached compile per source + theme, and a compiler failure returned as data
// instead of a thrown error. `@d2lang/d2` is faked so jsdom starts no worker.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const calls: { source: string; options: Record<string, unknown> }[] = []
let answer: (source: string) => Promise<string> = async (source) => `<svg>${source}</svg>`

vi.mock('@d2lang/d2', () => ({
  D2: class {
    async renderSVG(source: string, options: Record<string, unknown>): Promise<string> {
      calls.push({ source, options })
      return await answer(source)
    }
  },
}))

import {
  D2_CACHE_MAX_ENTRIES,
  clearDiagramCache,
  currentDiagramTheme,
  diagramOptions,
  diagramSalt,
  diagramThemeOf,
  renderD2,
} from './d2'

afterEach(() => {
  clearDiagramCache()
  calls.length = 0
})

beforeEach(() => {
  answer = async (source) => `<svg>${source}</svg>`
})

describe('the diagram theme rule', () => {
  it('draws light for the light theme and dark for every dark or custom theme', () => {
    expect(diagramThemeOf('light', true)).toBe('light')
    expect(diagramThemeOf('dark', false)).toBe('dark')
    expect(diagramThemeOf('Gentle', false)).toBe('dark')
    expect(diagramThemeOf('Gentleman-Cute', false)).toBe('dark')
    expect(diagramThemeOf('Gentleman-Sexy', false)).toBe('dark')
    expect(diagramThemeOf(null, false)).toBe('dark')
  })

  it('follows prefers-color-scheme for the system theme', () => {
    expect(diagramThemeOf('system', true)).toBe('dark')
    expect(diagramThemeOf('system', false)).toBe('light')
  })

  it('reads the root data-theme attribute of the document', () => {
    const previous = document.documentElement.getAttribute('data-theme')
    document.documentElement.setAttribute('data-theme', 'light')
    expect(currentDiagramTheme()).toBe('light')
    document.documentElement.setAttribute('data-theme', 'Gentle')
    expect(currentDiagramTheme()).toBe('dark')
    if (previous === null) document.documentElement.removeAttribute('data-theme')
    else document.documentElement.setAttribute('data-theme', previous)
  })
})

describe('the diagram compile options', () => {
  it('uses the light and dark D2 theme ids, padding and the source salt', () => {
    expect(diagramOptions('a -> b', 'light')).toMatchObject({
      themeID: 0,
      noXMLTag: true,
      pad: 24,
      center: true,
      salt: diagramSalt('a -> b'),
    })
    expect(diagramOptions('a -> b', 'dark')).toMatchObject({ themeID: 200 })
    expect(diagramSalt('a -> b')).not.toBe(diagramSalt('b -> c'))
  })
})

describe('one cached render per source and theme', () => {
  it('returns the SVG and compiles the same source once', async () => {
    const first = await renderD2('a -> b', 'dark')
    const second = await renderD2('a -> b', 'dark')

    expect(first).toEqual({ svg: '<svg>a -> b</svg>' })
    expect(second).toBe(first)
    expect(calls).toHaveLength(1)
    expect(calls[0].options.themeID).toBe(200)
  })

  it('compiles again for another theme or another source', async () => {
    await renderD2('a -> b', 'dark')
    await renderD2('a -> b', 'light')
    await renderD2('a -> c', 'light')

    expect(calls).toHaveLength(3)
    expect(calls.map((call) => call.options.themeID)).toEqual([200, 0, 0])
  })

  it('returns a compiler failure as data instead of throwing', async () => {
    answer = async () => {
      throw new Error('parse error at line 1')
    }
    expect(await renderD2('a ->', 'light')).toEqual({ error: 'parse error at line 1' })
  })

  it('evicts the least recently used render past the cache bound', async () => {
    for (let index = 0; index < D2_CACHE_MAX_ENTRIES; index += 1) {
      await renderD2(`a${index} -> b`, 'light')
    }
    expect(calls).toHaveLength(D2_CACHE_MAX_ENTRIES)

    await renderD2('fresh -> b', 'light')
    expect(calls).toHaveLength(D2_CACHE_MAX_ENTRIES + 1)
    await renderD2('a0 -> b', 'light')
    expect(calls).toHaveLength(D2_CACHE_MAX_ENTRIES + 2)
    const last = `a${D2_CACHE_MAX_ENTRIES - 1} -> b`
    const before = calls.length
    await renderD2(last, 'light')
    expect(calls).toHaveLength(before)
  })

  it('touches a cached hit so the oldest untouched render is evicted', async () => {
    for (let index = 0; index <= D2_CACHE_MAX_ENTRIES; index += 1) {
      await renderD2(`a${index} -> b`, 'light')
    }
    await renderD2('a1 -> b', 'light')
    const touched = calls.length
    await renderD2('fresh -> b', 'light')
    expect(calls).toHaveLength(touched + 1)
    await renderD2('a2 -> b', 'light')
    expect(calls).toHaveLength(touched + 2)
  })
})

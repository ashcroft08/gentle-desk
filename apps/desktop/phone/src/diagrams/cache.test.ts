// The diagram card's bounded client cache (pwa-parity S12, T14): keyed by theme
// and source, so repeated blocks and theme toggles do not re-post.

import { beforeEach, describe, expect, it } from 'vitest'
import {
  cachedDiagram,
  clearDiagramCache,
  diagramCacheStats,
  DIAGRAM_CACHE_MAX_ENTRIES,
  rememberDiagram,
} from './cache'

beforeEach(() => clearDiagramCache())

describe('the diagram cache', () => {
  it('keys an entry by theme and source and keeps the two themes apart', () => {
    rememberDiagram('light', 'a -> b', '<svg>light</svg>')
    rememberDiagram('dark', 'a -> b', '<svg>dark</svg>')

    expect(cachedDiagram('light', 'a -> b')).toBe('<svg>light</svg>')
    expect(cachedDiagram('dark', 'a -> b')).toBe('<svg>dark</svg>')
    expect(cachedDiagram('light', 'a -> c')).toBeUndefined()
  })

  it('bounds the cache and evicts the least recently used entry', () => {
    for (let index = 0; index < DIAGRAM_CACHE_MAX_ENTRIES; index += 1) {
      rememberDiagram('light', `s${index}`, `<svg>${index}</svg>`)
    }
    expect(diagramCacheStats().entries).toBe(DIAGRAM_CACHE_MAX_ENTRIES)

    // Reading s0 moves it to the newest slot, so s1 is the oldest when the
    // seventeenth entry pushes one out.
    expect(cachedDiagram('light', 's0')).toBe('<svg>0</svg>')
    rememberDiagram('light', 's-next', '<svg>next</svg>')

    expect(diagramCacheStats().entries).toBe(DIAGRAM_CACHE_MAX_ENTRIES)
    expect(cachedDiagram('light', 's1')).toBeUndefined()
    expect(cachedDiagram('light', 's0')).toBe('<svg>0</svg>')
    expect(cachedDiagram('light', 's-next')).toBe('<svg>next</svg>')
  })
})

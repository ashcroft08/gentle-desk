import { describe, expect, it } from 'vitest'
import { closeFileTab, openFileTab, selectFileTab, type TabModel } from './file-tabs'

const EMPTY: TabModel = { tabs: [], active: null }

describe('the file drawer tabs model', () => {
  it('opens a new tab active at the end and dedupes by path', () => {
    const one = openFileTab(EMPTY, 'a.txt')
    expect(one).toEqual({ tabs: [{ path: 'a.txt', line: null }], active: 'a.txt' })

    const two = openFileTab(one, 'b.txt')
    expect(two.tabs.map((tab) => tab.path)).toEqual(['a.txt', 'b.txt'])
    expect(two.active).toBe('b.txt')

    const again = openFileTab(two, 'a.txt', 42)
    expect(again.tabs.map((tab) => tab.path)).toEqual(['a.txt', 'b.txt'])
    expect(again.tabs[0]).toEqual({ path: 'a.txt', line: 42 })
    expect(again.active).toBe('a.txt')
  })

  it('updates the target line when an open tab is opened again', () => {
    const one = openFileTab(EMPTY, 'a.txt', 3)
    const moved = openFileTab(one, 'a.txt', 9)
    expect(moved.tabs).toEqual([{ path: 'a.txt', line: 9 }])
    const cleared = openFileTab(moved, 'a.txt')
    expect(cleared.tabs).toEqual([{ path: 'a.txt', line: null }])
  })

  it('selects only an open tab and leaves the model alone otherwise', () => {
    const model = openFileTab(openFileTab(EMPTY, 'a.txt'), 'b.txt')
    expect(selectFileTab(model, 'a.txt').active).toBe('a.txt')
    expect(selectFileTab(model, 'missing.txt')).toBe(model)
  })

  it('closes an inactive tab without moving the active one', () => {
    const model = openFileTab(openFileTab(openFileTab(EMPTY, 'a.txt'), 'b.txt'), 'c.txt')
    const activeA = selectFileTab(model, 'a.txt')
    const closed = closeFileTab(activeA, 'b.txt')
    expect(closed.closedActive).toBe(false)
    expect(closed.model.tabs.map((tab) => tab.path)).toEqual(['a.txt', 'c.txt'])
    expect(closed.model.active).toBe('a.txt')
  })

  it('closes the active tab onto its next neighbour, then the previous one, then empty', () => {
    const model = openFileTab(openFileTab(openFileTab(EMPTY, 'a.txt'), 'b.txt'), 'c.txt')
    const activeB = selectFileTab(model, 'b.txt')
    const next = closeFileTab(activeB, 'b.txt')
    expect(next.closedActive).toBe(true)
    expect(next.model.tabs.map((tab) => tab.path)).toEqual(['a.txt', 'c.txt'])
    expect(next.model.active).toBe('c.txt')

    const activeA = selectFileTab(next.model, 'a.txt')
    const prev = closeFileTab(activeA, 'a.txt')
    expect(prev.model.tabs.map((tab) => tab.path)).toEqual(['c.txt'])
    expect(prev.model.active).toBe('c.txt')

    const last = closeFileTab(selectFileTab(prev.model, 'c.txt'), 'c.txt')
    expect(last.closedActive).toBe(true)
    expect(last.model).toEqual({ tabs: [], active: null })
  })
})

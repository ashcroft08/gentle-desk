// The status panel's tablist rules (status-panel S1), one test per rule: the five
// sections in the artboard's order, the arrow keys walking them with a wrap, Home
// and End jumping to the ends, and every other key keeping its own meaning. The
// words and the counts are pinned where they live (`copy.test.ts`,
// `format.test.ts`) and what the tablist DRAWS is pinned in `StatePanel.test.ts`.
import { describe, expect, it } from 'vitest'
import { PANEL_TABS, PANEL_TAB_IDS, panelTabAfter } from './tabs'

describe('panelTabAfter', () => {
  it('walks the five sections with the arrow keys, wrapping at both ends', () => {
    expect(panelTabAfter('ArrowRight', 'changes')).toBe('tasks')
    expect(panelTabAfter('ArrowRight', 'tasks')).toBe('agents')
    expect(panelTabAfter('ArrowRight', 'review')).toBe('changes')
    expect(panelTabAfter('ArrowLeft', 'changes')).toBe('review')
    expect(panelTabAfter('ArrowDown', 'changes')).toBe('tasks')
    expect(panelTabAfter('ArrowUp', 'changes')).toBe('review')
  })

  it('jumps to the first and last section with Home and End', () => {
    expect(panelTabAfter('Home', 'review')).toBe(PANEL_TABS[0])
    expect(panelTabAfter('End', 'changes')).toBe(PANEL_TABS[PANEL_TABS.length - 1])
    expect(PANEL_TABS[PANEL_TABS.length - 1]).toBe('review')
  })

  it('leaves every other key alone', () => {
    for (const key of ['Enter', 'Tab', 'Escape', 'ArrowRightish', 'a']) {
      expect(panelTabAfter(key, 'changes')).toBeNull()
    }
  })

  it('keeps the artboard order and one id per tab', () => {
    expect(PANEL_TABS).toEqual(['changes', 'tasks', 'agents', 'jobs', 'review'])
    expect(new Set(Object.values(PANEL_TAB_IDS)).size).toBe(PANEL_TABS.length)
  })
})

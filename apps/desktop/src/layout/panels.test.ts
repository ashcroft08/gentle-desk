// The panel width rules (panel-resize): the ranges the user chose, the clamp
// every gesture obeys and the direction each edge moves.
import { describe, expect, it } from 'vitest'
import {
  clampPanel,
  clampWidths,
  DEFAULT_PANEL_WIDTHS,
  dragPanelWidth,
  PANEL_RANGES,
  PANEL_STEP,
  stepPanelWidth,
} from './panels'

describe('the panel width ranges', () => {
  it('uses the decided ranges and defaults', () => {
    expect(PANEL_RANGES.sidebar).toEqual({ min: 220, max: 420, default: 280 })
    expect(PANEL_RANGES.status).toEqual({ min: 280, max: 420, default: 320 })
    expect(PANEL_RANGES.thread).toEqual({ min: 260, max: 900, default: 360 })
    expect(PANEL_RANGES.terminal).toEqual({ min: 280, max: 900, default: 480 })
    expect(DEFAULT_PANEL_WIDTHS).toEqual({ sidebar: 280, status: 320, thread: 360, terminal: 480 })
  })

  it('clamps each panel into its own range and rounds to whole pixels', () => {
    expect(clampPanel('sidebar', 100)).toBe(220)
    expect(clampPanel('sidebar', 999)).toBe(420)
    expect(clampPanel('sidebar', 300.6)).toBe(301)
    expect(clampPanel('status', 100)).toBe(280)
    expect(clampPanel('status', 999)).toBe(420)
    expect(clampPanel('thread', 100)).toBe(260)
    expect(clampPanel('thread', 999)).toBe(900)
    expect(clampPanel('thread', Number.NaN)).toBe(360)
  })

  it('turns anything a state push may carry into clamped widths or defaults', () => {
    expect(clampWidths({ sidebar: 100, status: 400, thread: 900, terminal: 9_999 })).toEqual({
      sidebar: 220,
      status: 400,
      thread: 900,
      terminal: 900,
    })
    expect(clampWidths({ sidebar: 'wide', status: null })).toEqual(DEFAULT_PANEL_WIDTHS)
    expect(clampWidths(undefined)).toEqual(DEFAULT_PANEL_WIDTHS)
    expect(clampWidths('garbage')).toEqual(DEFAULT_PANEL_WIDTHS)
  })

  it('widens moving right for the sidebar and moving left for the right-hand panels', () => {
    expect(dragPanelWidth('sidebar', 280, 40)).toBe(320)
    expect(dragPanelWidth('sidebar', 280, -40)).toBe(240)
    expect(dragPanelWidth('status', 320, 40)).toBe(280)
    expect(dragPanelWidth('status', 320, -40)).toBe(360)
    expect(dragPanelWidth('thread', 360, 40)).toBe(320)
    expect(dragPanelWidth('thread', 360, -40)).toBe(400)
    expect(dragPanelWidth('thread', 360, -900)).toBe(900)
    expect(dragPanelWidth('sidebar', 400, 100)).toBe(420)
    expect(dragPanelWidth('status', 320, -900)).toBe(420)
    expect(dragPanelWidth('terminal', 480, -900)).toBe(900)
    expect(dragPanelWidth('terminal', 480, 40)).toBe(440)
  })

  it('steps one arrow key at a time and clamps at both ends', () => {
    expect(stepPanelWidth('sidebar', 280, 1)).toBe(280 + PANEL_STEP)
    expect(stepPanelWidth('sidebar', 280, -1)).toBe(280 - PANEL_STEP)
    expect(stepPanelWidth('status', 320, 1)).toBe(320 - PANEL_STEP)
    expect(stepPanelWidth('status', 320, -1)).toBe(320 + PANEL_STEP)
    expect(stepPanelWidth('thread', 360, 1)).toBe(360 - PANEL_STEP)
    expect(stepPanelWidth('sidebar', 420, 1)).toBe(420)
    expect(stepPanelWidth('thread', 260, 1)).toBe(260)
  })
})

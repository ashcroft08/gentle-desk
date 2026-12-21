// The ranges and pure maths of the resizable side panels (panel-resize): the
// left sidebar, the right status panel and the agent/subagent thread drawer.
// The same numbers live in the config's own layout module
// (`crates/runtime/src/app_config/layout.rs`): the bridge clamps on the way in
// and these keep the drag, the keyboard and the first paint inside the ranges.

/** One resizable panel: the sidebar on the left, the panel and thread on the right. */
export type PanelKey = 'sidebar' | 'status' | 'thread' | 'terminal'

/** The widths of the resizable panels, in logical pixels. */
export interface PanelWidths {
  sidebar: number
  status: number
  thread: number
  /** The terminal view that shares the right panel, with a wider range. */
  terminal: number
}

export interface PanelRange {
  min: number
  max: number
  default: number
}

/**
 * The user's limits: sidebar 220-420, status 280-420, terminal 280-900 (default
 * 480), thread 260-900 (default 360). The terminal shares the right panel with
 * the status panel but has its own, wider range (pwa fix: a terminal needs room).
 */
export const PANEL_RANGES: Record<PanelKey, PanelRange> = {
  sidebar: { min: 220, max: 420, default: 280 },
  status: { min: 280, max: 420, default: 320 },
  thread: { min: 260, max: 900, default: 360 },
  terminal: { min: 280, max: 900, default: 480 },
}

export const DEFAULT_PANEL_WIDTHS: PanelWidths = {
  sidebar: PANEL_RANGES.sidebar.default,
  status: PANEL_RANGES.status.default,
  thread: PANEL_RANGES.thread.default,
  terminal: PANEL_RANGES.terminal.default,
}

/** One arrow-key step, in pixels. */
export const PANEL_STEP = 16

/** One panel's width, clamped into its range and rounded to whole pixels. */
export function clampPanel(key: PanelKey, value: number): number {
  const range = PANEL_RANGES[key]
  if (!Number.isFinite(value)) return range.default
  return Math.min(range.max, Math.max(range.min, Math.round(value)))
}

/** Three widths from anything a state push may carry, each clamped or defaulted. */
export function clampWidths(raw: unknown): PanelWidths {
  const source = typeof raw === 'object' && raw !== null ? (raw as Record<string, unknown>) : {}
  const read = (key: PanelKey): number =>
    typeof source[key] === 'number' ? clampPanel(key, source[key] as number) : PANEL_RANGES[key].default
  return {
    sidebar: read('sidebar'),
    status: read('status'),
    thread: read('thread'),
    terminal: read('terminal'),
  }
}

/**
 * The width after the pointer moved `delta` px to the right from a drag that
 * started at `startWidth`. The sidebar widens moving right; the two panels on
 * the right side of the window widen moving left (their handle is their left edge).
 */
export function dragPanelWidth(key: PanelKey, startWidth: number, delta: number): number {
  return clampPanel(key, startWidth + (key === 'sidebar' ? delta : -delta))
}

/** The width after one keyboard step: `direction` +1 is ArrowRight (separator right). */
export function stepPanelWidth(key: PanelKey, width: number, direction: -1 | 1): number {
  return dragPanelWidth(key, width, direction * PANEL_STEP)
}

// The resizable panel widths as the web side holds them (panel-resize).
//
// Rust owns the choice (it lives in the app config and every push carries it);
// this module copies it, paints it on the shell's CSS custom properties and
// sends one `SetPanelWidths` intent when a drag ends, a key moves the handle or
// a double-click resets it. It keeps no copy in localStorage, for the reason
// `theme/paint.ts` gives: a second copy could disagree with the config.
import { dispatchIntent } from '../bridge'
import { commands, events } from '../contract/bindings'
import {
  clampPanel,
  clampWidths,
  DEFAULT_PANEL_WIDTHS,
  PANEL_RANGES,
  stepPanelWidth,
  type PanelKey,
  type PanelWidths,
} from './panels'

let widths = $state<PanelWidths>({ ...DEFAULT_PANEL_WIDTHS })
let committed: PanelWidths = { ...DEFAULT_PANEL_WIDTHS }
let subscribed = false
let pushed = false

/** The live widths, read reactively: a template reading `panelWidths.sidebar` redraws. */
export const panelWidths = {
  get sidebar(): number {
    return widths.sidebar
  },
  get status(): number {
    return widths.status
  },
  get thread(): number {
    return widths.thread
  },
  get terminal(): number {
    return widths.terminal
  },
}

/** Moves the live width while a drag is in flight, without sending anything yet. */
export function previewWidth(key: PanelKey, value: number): void {
  widths[key] = clampPanel(key, value)
}

/** Sends the clamped widths once the gesture ends; the same widths send nothing. */
export function commitWidths(): void {
  const next = clampWidths(widths)
  widths = next
  if (same(next, committed)) return
  committed = { ...next }
  void dispatchIntent({ type: 'SetPanelWidths', data: next })
}

/** One keyboard step (ArrowRight = +1, ArrowLeft = -1), committed at once. */
export function nudgeWidth(key: PanelKey, direction: -1 | 1): void {
  widths[key] = stepPanelWidth(key, widths[key], direction)
  commitWidths()
}

/** Jumps to a panel's minimum or maximum, committed at once. */
export function edgeWidth(key: PanelKey, edge: 'min' | 'max'): void {
  widths[key] = PANEL_RANGES[key][edge]
  commitWidths()
}

/** Double-click: back to the panel's default width, committed at once. */
export function resetWidth(key: PanelKey): void {
  widths[key] = PANEL_RANGES[key].default
  commitWidths()
}

/** Adopts widths from a state push (or a test): every member is clamped. */
export function adoptPanelWidths(raw: unknown): void {
  const next = clampWidths(raw)
  widths = next
  committed = { ...next }
}

/** Follows every pushed state and paints the first one before the app mounts. */
export async function startPanelWidths(): Promise<void> {
  if (!subscribed) {
    subscribed = true
    try {
      await events.stateChanged.listen((event) => {
        pushed = true
        adoptPanelWidths(event.payload.panel_widths)
      })
    } catch {
      // Without pushes the read below still adopts this run's widths.
    }
  }
  try {
    const view = await commands.getViewState()
    if (!pushed) adoptPanelWidths(view.panel_widths)
  } catch {
    // A bridge that cannot answer leaves the defaults standing.
  }
}

function same(left: PanelWidths, right: PanelWidths): boolean {
  return (
    left.sidebar === right.sidebar &&
    left.status === right.status &&
    left.thread === right.thread &&
    left.terminal === right.terminal
  )
}

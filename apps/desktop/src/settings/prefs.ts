// The Terminal and Files/Editor preferences (settings-improvements T1/T2): the
// defaults a run that chose none draws, the closed ranges each control keeps, and
// the one conversion the editor's highlight threshold needs.
//
// The values arrive from the config through the live push, already clamped there.
// These helpers are the PANE's own guard: a control the user moves can only land
// on a value inside the range, so a click can never send a number the config would
// have to fix, and a payload written before the fields existed reads as the
// defaults below - the same pair the current terminal and editor already draw.
import type {
  EditorPrefsView,
  MarkdownModeView,
  TerminalCursorStyleView,
  TerminalPrefsView,
  TerminalRightClickView,
  TerminalShellView,
} from '../contract/bindings'

/** The Terminal preferences of a run that chose none (the contract's defaults). */
export const DEFAULT_TERMINAL_PREFS: TerminalPrefsView = {
  shell: 'auto',
  font_size: 13,
  scrollback: 1000,
  cursor_blink: true,
  cursor_style: 'block',
  right_click: 'smart',
}

/** The Files / Editor preferences of a run that chose none. */
export const DEFAULT_EDITOR_PREFS: EditorPrefsView = {
  markdown_view: 'preview',
  font_size: 13,
  tab_size: 2,
  word_wrap: false,
  highlight_limit_kb: 200,
}

/** The terminal's font size range, in pixels. */
export const TERMINAL_FONT_MIN = 10
export const TERMINAL_FONT_MAX = 24
/** The scrollback presets the pane offers, in lines. */
export const SCROLLBACK_PRESETS: readonly number[] = [500, 1000, 2000, 5000]
/** The scrollback range the config keeps, in lines. */
export const SCROLLBACK_MIN = 100
export const SCROLLBACK_MAX = 10000

/** The editor's font size range, in pixels. */
export const EDITOR_FONT_MIN = 10
export const EDITOR_FONT_MAX = 24
/** The indentation presets, in spaces. */
export const TAB_SIZES: readonly number[] = [2, 4, 8]
/** The large-file highlight presets, in kilobytes (200 is the current default). */
export const HIGHLIGHT_PRESETS_KB: readonly number[] = [32, 64, 128, 200, 512, 1024]
export const HIGHLIGHT_MIN_KB = 32
export const HIGHLIGHT_MAX_KB = 1024

/** The shell choices, in the order the pane draws them. */
export const TERMINAL_SHELLS: readonly TerminalShellView[] = [
  'auto',
  'pwsh',
  'windows-powershell',
  'cmd',
  'git-bash',
]
export const CURSOR_STYLES: readonly TerminalCursorStyleView[] = ['block', 'underline', 'bar']
export const RIGHT_CLICK: readonly TerminalRightClickView[] = ['smart', 'paste', 'copy']
export const MARKDOWN_VIEWS: readonly MarkdownModeView[] = ['preview', 'split', 'edit']

/** `value` kept inside `[min, max]`; a non-finite value answers `min`. */
export function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min
  return Math.min(max, Math.max(min, Math.round(value)))
}

/** The number of bytes the editor skips highlighting above, for `kb`. */
export function highlightLimitBytes(kb: number): number {
  return Math.max(1, Math.round(kb) * 1000)
}

/** Whether `value` is one of the presets; a select uses it to keep an odd stored value visible. */
export function inPresets(value: number, presets: readonly number[]): boolean {
  return presets.includes(value)
}

// The closed option lists the safe settings cards offer (pwa-parity S11, T13b),
// matching the contracts and the desktop's own ranges.
import type {
  FontSizeView,
  FontView,
  MarkdownModeView,
  TerminalCursorStyleView,
  TerminalRightClickView,
  TerminalShellView,
  ThemeView,
} from '../../../src/phone/contract'

export const THEMES: readonly ThemeView[] = [
  'system',
  'dark',
  'Gentle',
  'Gentleman-Cute',
  'Gentleman-Sexy',
  'light',
]
export const FONTS: readonly FontView[] = ['system', 'arial', 'verdana', 'georgia']
export const FONT_SIZES: readonly FontSizeView[] = ['90', '100', '110', '125']
export const TERMINAL_SHELLS: readonly TerminalShellView[] = [
  'auto',
  'pwsh',
  'windows-powershell',
  'cmd',
  'git-bash',
]
export const SCROLLBACK_PRESETS: readonly number[] = [500, 1000, 2000, 5000]
export const CURSOR_STYLES: readonly TerminalCursorStyleView[] = ['block', 'underline', 'bar']
export const RIGHT_CLICK: readonly TerminalRightClickView[] = ['smart', 'paste', 'copy']
export const MARKDOWN_VIEWS: readonly MarkdownModeView[] = ['preview', 'split', 'edit']
export const TAB_SIZES: readonly number[] = [2, 4, 8]
export const HIGHLIGHT_PRESETS_KB: readonly number[] = [32, 64, 128, 200, 512, 1024]
export const FONT_PX: readonly number[] = Array.from({ length: 15 }, (_, index) => index + 10)

/** The presets plus an odd stored value, sorted, so a select never hides what
 *  the computer holds. */
export function withPreset(presets: readonly number[], value: number): number[] {
  return presets.includes(value) ? [...presets] : [...presets, value].sort((a, b) => a - b)
}

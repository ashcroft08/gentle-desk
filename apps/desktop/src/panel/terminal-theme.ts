// The terminal's theme bridge (embedded-terminal T2): maps the app's CSS tokens
// to xterm's theme and follows `data-theme` changes without remounting.
import type { ITheme } from '@xterm/xterm'

// Keep the prompt's Nerd Font glyphs (oh-my-posh/starship) readable when the
// user has one installed; plain monospace if not.
export const TERMINAL_FONT_FAMILY =
  "'Iosevka Nerd Font', 'Iosevka NF', 'Cascadia Mono NF', 'Cascadia Mono', 'Cascadia Code', ui-monospace, Consolas, monospace"

const FALLBACKS: Record<string, string> = {
  '--bg': '#0e1116',
  '--text': '#e4e8ee',
  '--accent': '#7aa2f7',
  '--tint': 'rgba(122, 162, 247, 0.25)',
  '--danger': '#ff8585',
  '--success': '#7edc9a',
  '--warning': '#e7b455',
  '--rose': '#ff76c4',
  '--syn-type': '#66d9ef',
  '--faint': '#7d8593',
}

function token(read: (name: string) => string, name: string): string {
  const value = read(name).trim()
  return value === '' ? (FALLBACKS[name] ?? '#e4e8ee') : value
}

export function themeFromVars(read: (name: string) => string): ITheme {
  const color = (name: string) => token(read, name)
  return {
    background: color('--bg'),
    foreground: color('--text'),
    cursor: color('--accent'),
    cursorAccent: color('--bg'),
    selectionBackground: color('--tint'),
    black: color('--bg'),
    red: color('--danger'),
    green: color('--success'),
    yellow: color('--warning'),
    blue: color('--accent'),
    magenta: color('--rose'),
    cyan: color('--syn-type'),
    white: color('--text'),
    brightBlack: color('--faint'),
    brightRed: color('--danger'),
    brightGreen: color('--success'),
    brightYellow: color('--warning'),
    brightBlue: color('--accent'),
    brightMagenta: color('--rose'),
    brightCyan: color('--syn-type'),
    brightWhite: color('--text'),
  }
}

export function readTerminalTheme(root: Element = document.documentElement): ITheme {
  const style = getComputedStyle(root)
  return themeFromVars((name) => style.getPropertyValue(name))
}

export function watchTerminalTheme(
  onChange: (theme: ITheme) => void,
  root: Element = document.documentElement,
): () => void {
  onChange(readTerminalTheme(root))
  if (typeof MutationObserver !== 'function') return () => {}
  const observer = new MutationObserver(() => onChange(readTerminalTheme(root)))
  observer.observe(root, { attributes: true, attributeFilter: ['data-theme'] })
  return () => observer.disconnect()
}

// The terminal's theme bridge (embedded-terminal T2): maps the app's CSS tokens
// to xterm's theme and follows `data-theme` changes without remounting.
import { describe, expect, it, vi } from 'vitest'
import { themeFromVars, watchTerminalTheme } from './terminal-theme'

const VARS: Record<string, string> = {
  '--bg': '#101010',
  '--text': '#eeeeee',
  '--accent': '#123456',
  '--danger': '#ff0000',
  '--success': '#00ff00',
  '--warning': '#ffff00',
  '--rose': '#ff00ff',
  '--syn-type': '#00ffff',
  '--muted': '#888888',
  '--faint': '#666666',
  '--tint': 'rgba(0, 0, 0, 0.2)',
}

describe('the terminal theme', () => {
  it('maps the app tokens into the xterm palette', () => {
    const theme = themeFromVars((name) => VARS[name] ?? '')
    expect(theme.background).toBe('#101010')
    expect(theme.foreground).toBe('#eeeeee')
    expect(theme.cursor).toBe('#123456')
    expect(theme.cursorAccent).toBe('#101010')
    expect(theme.selectionBackground).toBe('rgba(0, 0, 0, 0.2)')
    expect(theme.red).toBe('#ff0000')
    expect(theme.green).toBe('#00ff00')
    expect(theme.yellow).toBe('#ffff00')
    expect(theme.blue).toBe('#123456')
    expect(theme.magenta).toBe('#ff00ff')
    expect(theme.cyan).toBe('#00ffff')
    expect(theme.brightBlack).toBe('#666666')
    expect(theme.brightWhite).toBe('#eeeeee')
  })

  it('falls back to the dark palette when a token is missing', () => {
    const theme = themeFromVars(() => '')
    expect(theme.background).not.toBe('')
    expect(theme.foreground).not.toBe('')
    expect(theme.red).not.toBe('')
    expect(theme.cursor).not.toBe('')
  })

  it('reports the theme again when data-theme changes on the root', async () => {
    const onChange = vi.fn()
    const previous = document.documentElement.getAttribute('data-theme')
    const stop = watchTerminalTheme(onChange)
    expect(onChange).toHaveBeenCalledTimes(1)
    document.documentElement.setAttribute('data-theme', 'light')
    await vi.waitFor(() => expect(onChange).toHaveBeenCalledTimes(2))
    stop()
    document.documentElement.setAttribute('data-theme', 'dark')
    await Promise.resolve()
    expect(onChange).toHaveBeenCalledTimes(2)
    if (previous === null) document.documentElement.removeAttribute('data-theme')
    else document.documentElement.setAttribute('data-theme', previous)
  })
})

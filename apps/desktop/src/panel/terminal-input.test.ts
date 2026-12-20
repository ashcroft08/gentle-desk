// The terminal's keyboard shortcuts and clipboard paste path (embedded-terminal T2).
import { afterEach, describe, expect, it } from 'vitest'
import { installTerminalClipboard, removeTerminalClipboard } from '../test-support/terminal'
import { pasteInto, shortcutAction } from './terminal-input'

function key(over: Partial<KeyboardEventInit> & { key: string; type?: string }): KeyboardEvent {
  return new KeyboardEvent(over.type ?? 'keydown', { cancelable: true, ...over })
}

afterEach(removeTerminalClipboard)

describe('the terminal shortcuts', () => {
  it('maps Ctrl/Cmd+Shift+C and V to copy and paste only on keydown', () => {
    expect(shortcutAction(key({ key: 'C', ctrlKey: true, shiftKey: true }))).toBe('copy')
    expect(shortcutAction(key({ key: 'v', metaKey: true, shiftKey: true }))).toBe('paste')
    expect(shortcutAction(key({ key: 'c', ctrlKey: true }))).toBeNull()
    expect(shortcutAction(key({ key: 'v', ctrlKey: true, shiftKey: true, altKey: true }))).toBeNull()
    expect(shortcutAction(key({ key: 'C', ctrlKey: true, shiftKey: true, type: 'keyup' }))).toBeNull()
    expect(shortcutAction(key({ key: 'x', ctrlKey: true, shiftKey: true }))).toBeNull()
  })

  it('pastes the clipboard text into the terminal and refuses when there is none', async () => {
    const written: string[] = []
    installTerminalClipboard('echo hi\r')
    expect(await pasteInto((data) => written.push(data))).toBe(true)
    expect(written).toEqual(['echo hi\r'])

    installTerminalClipboard('')
    expect(await pasteInto((data) => written.push(data))).toBe(false)
    expect(written).toEqual(['echo hi\r'])

    removeTerminalClipboard()
    expect(await pasteInto((data) => written.push(data))).toBe(false)
  })
})

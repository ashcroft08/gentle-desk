import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { tick } from 'svelte'
import { setLanguage } from '../i18n/language.svelte'
import ContextMenuHost from './ContextMenuHost.svelte'
import { contextMenuCopy } from './copy'

const writeText = vi.fn<(text: string) => Promise<void>>(async () => {})
const readText = vi.fn(async () => 'pegado')

beforeEach(() => {
  setLanguage('en')
  writeText.mockClear()
  readText.mockClear()
  Object.defineProperty(navigator, 'clipboard', {
    configurable: true,
    value: { writeText, readText },
  })
  window.getSelection = vi.fn(() => ({ toString: () => 'selected text' }) as unknown as Selection)
})

afterEach(cleanup)

function rightClick(target: EventTarget, x = 20, y = 20): MouseEvent {
  const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: x, clientY: y })
  target.dispatchEvent(event)
  return event
}

describe('the app context menu', () => {
  it('replaces the native menu for a text selection with Copy only', async () => {
    render(ContextMenuHost)
    await tick()
    const event = rightClick(document.body)

    expect(event.defaultPrevented).toBe(true)
    await tick()
    expect(screen.getAllByRole('menuitem').map((item) => item.textContent?.trim())).toEqual(['Copy Ctrl+C'])
    expect(screen.queryByText('Inspect')).toBeNull()
    expect(screen.queryByText('Print')).toBeNull()

    await fireEvent.click(screen.getByRole('menuitem', { name: /Copy/ }))
    await waitFor(() => expect(writeText).toHaveBeenCalledWith('selected text'))
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('offers edit actions in a textarea and pastes into it', async () => {
    const textarea = document.createElement('textarea')
    textarea.value = 'hola mundo'
    document.body.appendChild(textarea)
    textarea.setSelectionRange(0, 4)
    render(ContextMenuHost)
    await tick()

    rightClick(textarea)
    await tick()
    expect(screen.getAllByRole('menuitem').map((item) => item.textContent)).toEqual([
      'Cut Ctrl+X',
      'Copy Ctrl+C',
      'Paste Ctrl+V',
      'Select all Ctrl+A',
    ])

    await fireEvent.click(screen.getByRole('menuitem', { name: /Paste/ }))
    await waitFor(() => expect(textarea.value).toBe('pegado mundo'))
    textarea.remove()
  })

  it('shows nothing for an empty non-editable right click', async () => {
    window.getSelection = vi.fn(() => ({ toString: () => '' }) as unknown as Selection)
    render(ContextMenuHost)
    await tick()
    const event = rightClick(document.body)

    expect(event.defaultPrevented).toBe(true)
    await tick()
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('closes with Escape and switches labels with the language', async () => {
    setLanguage('es')
    render(ContextMenuHost)
    await tick()
    rightClick(document.body)
    await tick()
    expect(screen.getByRole('menuitem', { name: /Copiar/ })).toBeTruthy()
    await fireEvent.keyDown(window, { key: 'Escape' })
    expect(screen.queryByRole('menu')).toBeNull()
    expect(contextMenuCopy('es').copy).toBe('Copiar')
  })
})

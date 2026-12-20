// The reply's copy control, once it has something to say (maintainer: «lo mismo en
// el chat cuando se copia una respuesta»): the icon turns into a check with the word
// beside it for a second and a half, in place, and a refused copy leaves the line
// that says so. The word is ANNOUNCED by the thread's one live region, which
// `Thread.test.ts` pins; this file pins what the button itself draws and copies.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import { APP_CSS } from '../styles/sheet'
import { setLanguage } from '../i18n/language.svelte'
import { installClipboard, type ClipboardStub } from '../test-support/clipboard'
import CopyButton from './CopyButton.svelte'

/** The reply, as the thread holds it - the exact string the shell would copy. */
const REPLY = 'The reply, as written.\n\nWith its markdown.'

/** The copy glyph, and the check a landed copy draws in its place. */
const COPY_PATH = 'M15 5.5H6.5A1.5 1.5 0 005 7v8.5'
const CHECK_PATH = 'M4 12.5l5 5L20 6.5'

// The testing library only cleans up on its own with vitest globals on.
afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

beforeEach(() => {
  setLanguage('en')
})

/** One rule's declarations, by its exact selector, comments removed. */
function declarations(selector: string): string {
  const start = APP_CSS.indexOf(`\n${selector} {`)
  if (start < 0) throw new Error(`no rule for ${selector}`)
  return APP_CSS.slice(start, APP_CSS.indexOf('}', start)).replace(/\/\*[\s\S]*?\*\//g, '')
}

/** The one control the component draws. */
function drawn(): HTMLElement {
  const { container } = render(CopyButton, { props: { text: REPLY } })
  return within(container).getByRole('button')
}

/** What an element says, whatever the template's whitespace. */
function said(element: HTMLElement): string {
  return (element.textContent ?? '').replace(/\s+/g, ' ').trim()
}

/** The path the icon is drawn with right now. */
function glyph(button: HTMLElement): string {
  return button.querySelector('svg path')?.getAttribute('d') ?? ''
}

describe('the reply’s copy control', () => {
  let clipboard: ClipboardStub

  beforeEach(() => {
    clipboard = installClipboard()
  })

  it('copies the reply’s own text, turns into a check and its word, and returns', async () => {
    vi.useFakeTimers()
    const button = drawn()

    expect(glyph(button)).toBe(COPY_PATH)
    expect(said(button)).toBe('')

    await fireEvent.click(button)

    expect(clipboard.written).toEqual([REPLY])
    expect(glyph(button)).toBe(CHECK_PATH)
    expect(said(button)).toBe('Copied')

    await vi.advanceTimersByTimeAsync(1499)
    expect(glyph(button)).toBe(CHECK_PATH)

    await vi.advanceTimersByTimeAsync(1)
    expect(glyph(button)).toBe(COPY_PATH)
    expect(said(button)).toBe('')
  })

  it('says a copy the system refused, and returns the same way', async () => {
    vi.useFakeTimers()
    clipboard.refuse()
    const button = drawn()

    await fireEvent.click(button)

    expect(said(button)).toBe("Couldn't copy")
    expect(clipboard.written).toEqual([])

    await vi.advanceTimersByTimeAsync(1500)
    expect(said(button)).toBe('')
  })

  it('says the Spanish word too, and stays an icon', async () => {
    vi.useFakeTimers()
    setLanguage('es')
    const button = drawn()

    await fireEvent.click(button)

    expect(said(button)).toBe('Copiado')
    expect(button.querySelector('svg')).not.toBeNull()
  })

  it('gives the word its room without covering anything', () => {
    // The state is its own selector: the button grows to hold the word, says it
    // at full strength (the hover reveal is not what shows it), and draws it in
    // the app's own type. The colour is what separates a copy from a refusal.
    expect(declarations('.copy.copy-said')).toContain('width: auto')
    expect(declarations('.copy.copy-said')).toContain('opacity: 1')
    expect(declarations('.copy.copy-copied')).toContain('color: var(--success)')
    expect(declarations('.copy.copy-failed')).toContain('color: var(--danger)')
    expect(declarations('.copy-word')).toContain('font-size')
    // Nothing is positioned over the thread: the word sits in the button.
    expect(declarations('.copy-word')).not.toContain('position: absolute')
  })
})

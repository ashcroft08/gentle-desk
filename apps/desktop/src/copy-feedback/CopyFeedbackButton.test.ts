// The settings' copy button (maintainer: «puedes poner un mensaje de copiado en el
// portapapeles o copiado algo asi para avisar al usuario que se copio uno de los
// enlaces»): on a copy that landed the button itself becomes "✓ Copied" for a
// second and a half and then returns, nothing covers anything, and a screen reader
// hears the same word through one polite live region. A copy the system refuses
// says so in the same place, and the button returns just the same.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import { setLanguage } from '../i18n/language.svelte'
import { installClipboard, type ClipboardStub } from '../test-support/clipboard'
import CopyFeedbackButton from './CopyFeedbackButton.svelte'

/** The line the buttons of the phone section hand over. */
const LINE = 'tailscale serve --bg http://127.0.0.1:47480/abc'

// The testing library only cleans up on its own with vitest globals on.
afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

beforeEach(() => {
  setLanguage('en')
})

/** The button and the live region beside it, drawn together. */
function drawn(): { container: HTMLElement; button: HTMLElement; say: HTMLElement } {
  const { container } = render(CopyFeedbackButton, { props: { text: LINE, label: 'Copy' } })
  return {
    container,
    button: within(container).getByRole('button', { name: 'Copy' }),
    say: within(container).getByRole('status'),
  }
}

/** A copied button says its word whole, whatever the template's whitespace. */
function said(element: HTMLElement): string {
  return (element.textContent ?? '').replace(/\s+/g, ' ').trim()
}

describe('the settings’ copy button', () => {
  let clipboard: ClipboardStub

  beforeEach(() => {
    clipboard = installClipboard()
  })

  it('turns into its own word for a copy that landed, and returns by itself', async () => {
    vi.useFakeTimers()
    const { button, say } = drawn()

    expect(said(button)).toBe('Copy')
    expect(said(say)).toBe('')

    await fireEvent.click(button)

    expect(clipboard.written).toEqual([LINE])
    expect(said(button)).toBe('✓ Copied')
    expect(said(say)).toBe('Copied')

    await vi.advanceTimersByTimeAsync(1499)
    expect(said(button)).toBe('✓ Copied')

    await vi.advanceTimersByTimeAsync(1)
    expect(said(button)).toBe('Copy')
    expect(said(say)).toBe('')
  })

  it('says a refused copy in the same place, and returns the same way', async () => {
    vi.useFakeTimers()
    clipboard.refuse()
    const { button, say } = drawn()

    await fireEvent.click(button)

    expect(said(button)).toBe("Couldn't copy")
    expect(said(say)).toBe("Couldn't copy")

    await vi.advanceTimersByTimeAsync(1500)
    expect(said(button)).toBe('Copy')
    expect(said(say)).toBe('')
  })

  it('says a surface with no clipboard at all, and writes nothing', async () => {
    clipboard.remove()
    const { button, say } = drawn()

    await fireEvent.click(button)

    expect(said(button)).toBe("Couldn't copy")
    expect(said(say)).toBe("Couldn't copy")
    expect(clipboard.written).toEqual([])
  })

  it('keeps its accessible name while the word is drawn', async () => {
    vi.useFakeTimers()
    const { container, button } = drawn()

    await fireEvent.click(button)

    // The name a screen reader reads on the control does not change under it;
    // the word is announced by the live region instead.
    expect(within(container).getByRole('button', { name: 'Copy' })).toBe(button)
    expect(container.querySelector('[role="status"]')?.getAttribute('aria-live')).toBe('polite')
  })

  it('says the Spanish word too', async () => {
    vi.useFakeTimers()
    setLanguage('es')
    const { container } = drawn()

    await fireEvent.click(within(container).getByRole('button'))

    expect(said(within(container).getByRole('button'))).toBe('✓ Copiado')
    expect(said(within(container).getByRole('status'))).toBe('Copiado')
  })
})

// The Phone section's copy buttons, once they have something to say (maintainer:
// «puedes poner un mensaje de copiado en el portapapeles o copiado algo asi para
// avisar al usuario que se copio uno de los enlaces»): the serve line and the
// address say "✓ Copied" in place for a second and a half, a refused copy says so,
// and the word reaches a screen reader through one polite live region.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { installClipboard, type ClipboardStub } from '../test-support/clipboard'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { phoneCopy } from './phone-copy'
import PhonePane from './PhonePane.svelte'

const MACHINE = 'mi-pc.mi-red.ts.net'
const PREFIX = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef'
const PORT = 47480
const COMMAND = `tailscale serve --bg http://127.0.0.1:${PORT}/${PREFIX}`
const ADDRESS = `https://${MACHINE}/`

// The testing library only cleans up on its own with vitest globals on.
afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
  setHandler('dispatch_intent', () => ({}))
})

/** The slice of a run that is on and not published yet: the two copyable lines. */
function on(): PhoneView {
  return {
    on: true,
    running: true,
    port: PORT,
    prefix: PREFIX,
    command: COMMAND,
    address: ADDRESS,
    listening: [`127.0.0.1:${PORT}`],
    tailnet: { type: 'Ready', data: { machine: MACHINE, owner_verified: true } },
    published: false,
    notice: null,
    push: false,
    push_devices: [],
  }
}

/** The pane, drawn with the slice it is given. */
function pane(): HTMLElement {
  return render(PhonePane, { props: { phone: on() } }).container
}

/**
 * The two copy buttons, in the order the steps draw them - named in the language the
 * pane is drawn in, because the button's accessible name is its label (the action),
 * never the word the feedback leaves.
 */
function copies(panel: HTMLElement, language: 'en' | 'es' = 'en'): HTMLElement[] {
  return within(panel).getAllByRole('button', { name: phoneCopy(language).copy })
}

/** What an element says, whatever the template's whitespace. */
function said(element: HTMLElement): string {
  return (element.textContent ?? '').replace(/\s+/g, ' ').trim()
}

describe('the Phone section’s copy feedback', () => {
  let clipboard: ClipboardStub

  beforeEach(() => {
    clipboard = installClipboard()
  })

  it('says it copied on the line that was copied, and nowhere else', async () => {
    vi.useFakeTimers()
    const panel = pane()
    const [serve, address] = copies(panel)

    await fireEvent.click(serve)

    expect(clipboard.written).toEqual([COMMAND])
    expect(said(serve)).toBe('✓ Copied')
    expect(said(address)).toBe('Copy')
    expect(within(serve.parentElement!).getByRole('status')).toBeTruthy()
  })

  it('returns to the plain word by itself, a second and a half later', async () => {
    vi.useFakeTimers()
    const panel = pane()
    const [serve] = copies(panel)

    await fireEvent.click(serve)
    await vi.advanceTimersByTimeAsync(1499)
    expect(said(serve)).toBe('✓ Copied')

    await vi.advanceTimersByTimeAsync(1)
    expect(said(serve)).toBe('Copy')
    expect(said(within(serve.parentElement!).getByRole('status'))).toBe('')
  })

  it('says a refused copy instead, with the address it could not copy', async () => {
    vi.useFakeTimers()
    clipboard.refuse()
    const panel = pane()
    const [, address] = copies(panel)

    await fireEvent.click(address)

    expect(said(address)).toBe("Couldn't copy")
    expect(said(within(address.parentElement!).getByRole('status'))).toBe("Couldn't copy")
    expect(clipboard.written).toEqual([])
  })

  it('says the Spanish word on the published address too', async () => {
    vi.useFakeTimers()
    setLanguage('es')
    const panel = pane()
    const [, address] = copies(panel, 'es')

    await fireEvent.click(address)

    expect(said(address)).toBe('✓ Copiado')
    expect(said(within(address.parentElement!).getByRole('status'))).toBe('Copiado')
  })
})

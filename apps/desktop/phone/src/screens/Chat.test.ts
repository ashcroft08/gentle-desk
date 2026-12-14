// A chat on the phone (phone-access S5, artboard screen B): the live thread drawn
// with the window's own rows, the phase-1 note, and the pill that returns to the
// last row when something arrived below while the reader was up in the history.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { adoptLanguage } from '../../../src/i18n/language.svelte'
import { chat, detail, message, thought, tool } from '../../../src/test-support/phone'
import { phoneCopy } from '../copy'
import ChatScreen from './Chat.svelte'

const ES = phoneCopy('es')
const ROW = chat('chat-one', { title: 'Seguimos con gentle-desk' })

// The page adopts the desktop's language when the first snapshot lands
// (`App.svelte`), which is what makes the reused components read Spanish too.
beforeEach(() => adoptLanguage('es'))

afterEach(cleanup)

/** The thread the artboard draws: a prompt, a thought, a tool call and a reply. */
const ITEMS = [
  message('msg-1', 'User', 'Corré los tests del core y decime cuántos pasaron.'),
  thought('think-1'),
  tool('tool-1'),
  message('msg-2', 'Assistant', 'Pasaron **463** tests, 0 fallaron.'),
]

describe('a chat, read only', () => {
  it("draws the thread with the window's own rows, oldest first", () => {
    render(ChatScreen, { detail: detail(ROW, { items: ITEMS }), copy: ES })

    expect(screen.getByText('Corré los tests del core y decime cuántos pasaron.')).toBeTruthy()
    // The reasoning row and the tool card are the desktop components: their own
    // words, not a phone copy of them.
    expect(screen.getByRole('button', { name: /Pensamiento/ })).toBeTruthy()
    expect(screen.getAllByText('bash').length).toBeGreaterThan(0)
    expect(screen.getByText('cargo test -p gentle-core')).toBeTruthy()
    // The assistant's reply is rendered markdown, as the window renders it.
    expect(screen.getByText('463').tagName).toBe('STRONG')
  })

  it('says which earlier rows the window left out, instead of cutting them silently', () => {
    render(ChatScreen, { detail: detail(ROW, { items: ITEMS, dropped: 42 }), copy: ES })

    expect(screen.getByText('42 filas anteriores no están')).toBeTruthy()
  })

  it('draws the phase-1 note: watching only, with no composer and no acting button', () => {
    render(ChatScreen, { detail: detail(ROW, { items: ITEMS }), copy: ES })

    expect(
      screen.getByText(
        'Fase 1: solo mirar. Para escribir, detener o responder, usa la app de la computadora (fase 2).',
      ),
    ).toBeTruthy()
    expect(screen.queryByRole('textbox')).toBeNull()
    expect(screen.queryByRole('button', { name: /Enviar|Detener|Responder/ })).toBeNull()
  })

  it('draws the working line while the chat is running a turn', () => {
    render(ChatScreen, { detail: detail(ROW, { items: ITEMS, working: true }), copy: ES })

    expect(screen.getByText('Trabajando')).toBeTruthy()
  })

  it('draws no working line while nothing runs', () => {
    render(ChatScreen, { detail: detail(ROW, { items: ITEMS }), copy: ES })

    expect(screen.queryByText('Trabajando')).toBeNull()
  })

  it('offers the pill only for what arrived below while the reader was up in the thread', async () => {
    const view = render(ChatScreen, { detail: detail(ROW, { items: ITEMS }), copy: ES })
    // Nothing has arrived below the reader yet, so there is nothing to go back to.
    expect(screen.queryByRole('button', { name: /Ir a lo último/ })).toBeNull()

    // The reader scrolled up: 500px of thread are below the fold.
    const scroller = view.container.querySelector('.pwa-scroll') as HTMLElement
    Object.defineProperty(scroller, 'scrollHeight', { value: 1000, configurable: true })
    Object.defineProperty(scroller, 'clientHeight', { value: 400, configurable: true })
    scroller.scrollTop = 100
    await fireEvent.scroll(scroller)

    // One more row arrives in the live snapshot while they are not following it.
    await view.rerender({
      detail: detail(ROW, { items: [...ITEMS, message('msg-3', 'Assistant', 'Y el panel, verde.')] }),
      copy: ES,
    })

    const pill = await screen.findByRole('button', { name: 'Ir a lo último, 1 mensaje nuevo' })
    expect(pill.textContent?.trim()).toBe('↓ 1 nuevo')
  })

  it('says the chat has nothing to show yet, in the app language', () => {
    render(ChatScreen, { detail: detail(ROW, { items: [] }), copy: phoneCopy('en') })

    expect(screen.getByText('This chat has nothing to show yet')).toBeTruthy()
    expect(screen.getByText(/^Phase 1/)).toBeTruthy()
  })
})

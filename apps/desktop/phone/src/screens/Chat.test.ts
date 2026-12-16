// A chat on the phone (phone-access S5, S6 P2, artboard 02-pwa.html screen B and
// 03-pwa-actions.html E/G): the live thread drawn with the window's own rows, the
// composer dock under it, and the pending question in that dock's own place.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { adoptLanguage } from '../../../src/i18n/language.svelte'
import type { Act, ActRequest } from '../act'
import { chat, chrome, confirmDialog, detail, message, thought, tool } from '../../../src/test-support/phone'
import { composerCopy } from '../composer/copy'
import { resetDrafts } from '../composer/draftStore.svelte'
import { phoneCopy } from '../copy'
import ChatScreen from './Chat.svelte'

const ES = phoneCopy('es')
const ROWS = composerCopy('es')
const ROW = chat('chat-one', { title: 'Seguimos con gentle-desk' })

// The page adopts the desktop's language when the first snapshot lands
// (`App.svelte`), which is what makes the reused components read Spanish too.
beforeEach(() => adoptLanguage('es'))

afterEach(() => {
  cleanup()
  resetDrafts()
})

/** An `act` that records what it was asked and answers the one outcome. */
function recorder() {
  const seen: ActRequest[] = []
  const act: Act = async (request) => {
    seen.push(request)
    return { ok: true, queued: false, stopped: false }
  }
  return { act, seen }
}

/** Lets the request's continuation and Svelte's update both land. */
async function settle(): Promise<void> {
  await tick()
  await tick()
}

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

  it('draws the composer dock and no phase-1 note: watching and acting are one screen', () => {
    render(ChatScreen, { detail: detail(ROW, { items: ITEMS }), copy: ES, act: recorder().act })

    // The phase-1 note is gone: acting exists, so nothing promises it is coming.
    expect(screen.queryByText(/Fase 1|Phase 1/)).toBeNull()
    expect(screen.getByRole('textbox').tagName).toBe('TEXTAREA')
    expect(screen.getByRole('button', { name: ROWS.send })).toBeTruthy()
    expect(screen.getByText(ROWS.hint)).toBeTruthy()
  })

  it('sends a prompt to THAT chat, from the dock under its thread', async () => {
    const { act, seen } = recorder()
    render(ChatScreen, { detail: detail(ROW, { items: ITEMS }), copy: ES, act })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'Ahora corré clippy' } })
    await fireEvent.keyDown(box, { key: 'Enter' })
    await settle()

    expect(seen).toEqual([{ kind: 'send', chat: 'chat-one', text: 'Ahora corré clippy' }])
  })

  it('puts the pending question in the composer place, and gives the dock back when it is answered', async () => {
    const view = render(ChatScreen, {
      detail: detail(ROW, { items: ITEMS, dialog: confirmDialog() }),
      copy: ES,
      act: recorder().act,
    })

    expect(screen.getByRole('group', { name: ROWS.needsYou })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Sí' })).toBeTruthy()
    // One zone: while a question waits, the composer is not under it as well.
    expect(screen.queryByRole('textbox')).toBeNull()

    await view.rerender({
      detail: detail(ROW, { items: ITEMS }),
      copy: ES,
      act: recorder().act,
    })
    await settle()
    expect(screen.queryByRole('button', { name: 'Sí' })).toBeNull()
    expect(screen.getByRole('textbox')).toBeTruthy()
  })

  it('tells the question zone how many questions wait, from the snapshot', () => {
    // Artboard G (L12): one question at a time, and the count is the snapshot's
    // own - the phone invents nothing.
    render(ChatScreen, {
      detail: detail(ROW, { items: ITEMS, dialog: confirmDialog(), dialogs: 2 }),
      copy: ES,
      act: recorder().act,
    })

    expect(screen.getByText('Pregunta 1 de 2')).toBeTruthy()
  })

  it('draws no counter while the chat waits on one question alone', () => {
    render(ChatScreen, {
      detail: detail(ROW, { items: ITEMS, dialog: confirmDialog(), dialogs: 1 }),
      copy: ES,
      act: recorder().act,
    })

    expect(screen.queryByText(/Pregunta \d/)).toBeNull()
  })

  it('answers one question, and offers the question the next snapshot carries', async () => {
    const { act, seen } = recorder()
    const view = render(ChatScreen, {
      detail: detail(ROW, { items: ITEMS, dialog: confirmDialog() }),
      copy: ES,
      act,
    })

    await fireEvent.click(screen.getByRole('button', { name: 'Sí' }))
    await settle()
    expect(seen).toHaveLength(1)

    // The push that proves the answer landed carries the next question (or none).
    await view.rerender({
      detail: detail(ROW, { items: ITEMS, dialog: confirmDialog({ id: 'dlg-next', title: '¿Sigo?' }) }),
      copy: ES,
      act,
    })
    await settle()

    expect(screen.getByText('¿Sigo?')).toBeTruthy()
    expect((screen.getByRole('button', { name: 'Sí' }) as HTMLButtonElement).disabled).toBe(false)
  })

  it('draws Stop while the chat works, and asks before stopping it', async () => {
    render(ChatScreen, { detail: detail(ROW, { working: true }), copy: ES, act: recorder().act })

    expect(screen.getByRole('button', { name: ROWS.stop })).toBeTruthy()
    expect(screen.queryByRole('button', { name: ROWS.send })).toBeNull()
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
    render(ChatScreen, {
      detail: detail(ROW, { items: [], chrome: chrome({ language: 'en' }) }),
      copy: phoneCopy('en'),
      act: recorder().act,
    })

    expect(screen.getByText('This chat has nothing to show yet')).toBeTruthy()
    // The snapshot's own language reaches the dock's words (S5).
    expect(screen.getByText(composerCopy('en').hint)).toBeTruthy()
  })

  it('keeps the row DOM of every message a new snapshot did not change', async () => {
    const view = render(ChatScreen, { detail: detail(ROW, { items: ITEMS }), copy: ES })
    const prompt = screen.getByText('Corré los tests del core y decime cuántos pasaron.').closest('.pwa-u')
    const reply = screen.getByText('463').closest('.pwa-a')

    const nextItems = ITEMS.map((item) =>
      item.data.id === 'msg-2'
        ? message('msg-2', 'Assistant', 'Pasaron **464** tests, 0 fallaron.')
        : item,
    )
    await view.rerender({ detail: detail(ROW, { items: nextItems }), copy: ES })

    expect(screen.getByText('464')).toBeTruthy()
    expect(
      screen.getByText('Corré los tests del core y decime cuántos pasaron.').closest('.pwa-u'),
    ).toBe(prompt)
    expect(screen.getByText('464').closest('.pwa-a')).toBe(reply)
  })
})

// The phone's composer dock (phone-access S6 P2, artboard 03-pwa-actions.html: E
// while the agent is free, F while it works, H the second tap Stop asks for): the
// growing box, Send, the hint under it, Stop in Send's place, the one quiet line a
// refusal is shown as, and the draft that survives every failure.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it } from 'vitest'
import { composerCopy } from '../composer/copy'
import { type Act, type ActOutcome, type ActRequest } from '../act'
import Dock from '../composer/Dock.svelte'
import { resetDrafts } from './draftStore.svelte'

const ES = composerCopy('es')

afterEach(() => {
  cleanup()
  resetDrafts()
})

/** An `act` that records every request and answers `outcome`. */
function recorder(outcome: ActOutcome = { ok: true, queued: false, stopped: false }) {
  const seen: ActRequest[] = []
  const act: Act = async (request) => {
    seen.push(request)
    return outcome
  }
  return { act, seen }
}

/** An `act` that answers only when the case says so: the pending state's own. */
function deferred() {
  let release: (outcome: ActOutcome) => void = () => {}
  const seen: ActRequest[] = []
  const act: Act = (request) => {
    seen.push(request)
    return new Promise((resolve) => {
      release = resolve
    })
  }
  return { act, seen, resolve: (outcome: ActOutcome) => release(outcome) }
}

/** Lets the request's continuation and Svelte's update both land. */
async function settle(): Promise<void> {
  await tick()
  await tick()
}

/** Types `text` into the box, as a thumb would. */
async function type(text: string): Promise<HTMLElement> {
  const box = screen.getByRole('textbox')
  await fireEvent.input(box, { target: { value: text } })
  await settle()
  return box
}

/** Renders the dock on a chat `working` or waiting (`queued`). */
function dock(working: boolean, act: Act, queued = false, queuedCount = 0) {
  return render(Dock, {
    chat: 'chat-one',
    working,
    queued,
    queuedCount,
    language: 'es' as const,
    act,
  })
}

describe('the dock while the agent is free (E)', () => {
  it('draws a text box, a Send and the hint line, with Send off while the box is blank', () => {
    dock(false, recorder().act)

    expect(screen.getByRole('textbox').tagName).toBe('TEXTAREA')
    const send = screen.getByRole('button', { name: ES.send }) as HTMLButtonElement
    expect(send.disabled).toBe(true)
    expect(screen.getByText(ES.hint)).toBeTruthy()
  })

  // The maintainer's phone showed a small grey bar at the right edge INSIDE the
  // empty box: the box's own height floor was 32px, one pixel shorter than one
  // line plus its padding, so the textarea drew its own scrollbar. An empty box
  // is left to the browser to size (nothing to measure yet), which is exactly
  // one line tall, and the bar stays hidden until the draft passes the maximum.
  it('leaves an empty box to the browser to size, and draws no bar inside it', async () => {
    const { container } = dock(false, recorder().act)
    await settle()

    const box = container.querySelector('.pwa-ta') as HTMLTextAreaElement
    expect(box.style.height).toBe('auto')
    expect(box.classList.contains('pwa-ta-full')).toBe(false)
  })

  it('sends the trimmed draft once on Enter and clears the box when the server answered', async () => {
    const { act, seen } = recorder()
    dock(false, act)
    const box = await type('  Ahora corré clippy  ')
    expect((screen.getByRole('button', { name: ES.send }) as HTMLButtonElement).disabled).toBe(false)

    await fireEvent.keyDown(box, { key: 'Enter' })
    await settle()

    expect(seen).toEqual([{ kind: 'send', chat: 'chat-one', text: 'Ahora corré clippy' }])
    // Cleared only once the server said the prompt went out, never before.
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
  })

  it('leaves Shift+Enter to the box, which keeps the draft and sends nothing', async () => {
    const { act, seen } = recorder()
    dock(false, act)
    const box = await type('una línea\n')

    await fireEvent.keyDown(box, { key: 'Enter', shiftKey: true })
    await settle()

    expect(seen).toEqual([])
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('una línea\n')
  })

  it('sends nothing on Enter while the box is only spaces', async () => {
    const { act, seen } = recorder()
    dock(false, act)
    const box = await type('   ')

    await fireEvent.keyDown(box, { key: 'Enter' })
    await settle()

    expect(seen).toEqual([])
    expect((screen.getByRole('button', { name: ES.send }) as HTMLButtonElement).disabled).toBe(true)
  })
})

describe('the dock while the agent works (F, L13, S3)', () => {
  it('keeps Stop, offers Send once there is text, and queues a prompt typed while the turn runs', async () => {
    const { act, seen } = recorder({ ok: true, queued: true, stopped: false })
    dock(true, act)

    expect(screen.getByRole('button', { name: ES.stop })).toBeTruthy()
    expect(screen.getByText(ES.workingHint)).toBeTruthy()

    const box = await type('esto espera al turno siguiente')
    expect((box as HTMLTextAreaElement).disabled).toBe(false)
    expect(screen.getByRole('button', { name: ES.send })).toBeTruthy()
    await fireEvent.keyDown(box, { key: 'Enter' })
    await settle()

    expect(seen).toEqual([
      { kind: 'send', chat: 'chat-one', text: 'esto espera al turno siguiente' },
    ])
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
  })

  it('shows the queued state and allows a second waiting prompt, blocking the third', async () => {
    dock(true, recorder().act, true, 1)
    await type('segundo')
    expect(screen.getByText(ES.queuedHint)).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.stop })).toBeTruthy()
    expect((screen.getByRole('button', { name: ES.send }) as HTMLButtonElement).disabled).toBe(false)
    cleanup()
    resetDrafts()

    dock(true, recorder().act, true, 2)
    await type('tercero')
    const send = screen.getByRole('button', { name: ES.send }) as HTMLButtonElement
    expect(send.disabled).toBe(true)
  })

  it('stops only after the second tap, and never before the sheet is confirmed', async () => {
    const { act, seen } = recorder({ ok: true, queued: false, stopped: true })
    dock(true, act)

    await fireEvent.click(screen.getByRole('button', { name: ES.stop }))
    await settle()
    // H: the first tap only asks.
    expect(seen).toEqual([])
    expect(screen.getByRole('dialog')).toBeTruthy()

    await fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: ES.stopConfirm }))
    await settle()
    expect(seen).toEqual([{ kind: 'stop', chat: 'chat-one' }])
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('gives the focus back to Stop when the sheet is dismissed', async () => {
    dock(true, recorder().act)
    const stop = screen.getByRole('button', { name: ES.stop })
    // A tap focuses the control it lands on; that is the focus the sheet returns.
    stop.focus()
    await fireEvent.click(stop)
    await settle()
    await fireEvent.keyDown(document.body, { key: 'Escape' })
    await settle()

    expect(screen.queryByRole('dialog')).toBeNull()
    expect(document.activeElement).toBe(stop)
  })
})

describe('one action at a time', () => {
  it('draws the pending word and takes no second tap while the prompt is on the wire', async () => {
    const { act, seen, resolve } = deferred()
    dock(false, act)
    const box = await type('hola')

    await fireEvent.click(screen.getByRole('button', { name: ES.send }))
    await settle()
    const pending = screen.getByRole('button', { name: ES.sending }) as HTMLButtonElement
    expect(pending.disabled).toBe(true)
    // The text stays until the answer says it went out.
    expect((box as HTMLTextAreaElement).value).toBe('hola')

    await fireEvent.click(pending)
    await settle()
    expect(seen).toHaveLength(1)

    resolve({ ok: true, queued: false, stopped: false })
    await settle()
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
  })
})

describe('a refusal is one quiet line, and the draft stays', () => {
  const failures = Object.keys(ES.refusals) as (keyof typeof ES.refusals)[]

  it.each(failures)('shows the `%s` line in the app language and keeps the typed text', async (key) => {
    const { act } = recorder({ ok: false, failure: key, status: 409 })
    dock(false, act)
    const box = await type('no lo pierdas')

    await fireEvent.click(screen.getByRole('button', { name: ES.send }))
    await settle()

    expect(screen.getByText(ES.refusals[key])).toBeTruthy()
    expect((box as HTMLTextAreaElement).value).toBe('no lo pierdas')
  })

  it('words the same refusal in English when the app is in English', async () => {
    const EN = composerCopy('en')
    const { act } = recorder({ ok: false, failure: 'network', status: null })
    render(Dock, { chat: 'chat-one', working: false, language: 'en' as const, act })
    await type('hola')

    await fireEvent.click(screen.getByRole('button', { name: EN.send }))
    await settle()

    expect(screen.getByText(EN.refusals.network)).toBeTruthy()
  })

  it('drops the last line the moment another action starts', async () => {
    const { act, resolve, seen } = deferred()
    dock(false, act)
    await type('hola')

    await fireEvent.click(screen.getByRole('button', { name: ES.send }))
    await settle()
    resolve({ ok: false, failure: 'busy', status: 409 })
    await settle()
    expect(screen.getByText(ES.refusals.busy)).toBeTruthy()

    // The next attempt clears the old line as it starts: one line, never a list.
    await fireEvent.click(screen.getByRole('button', { name: ES.send }))
    await settle()
    expect(seen).toHaveLength(2)
    expect(screen.queryByText(ES.refusals.busy)).toBeNull()
  })
})

describe('the queued prompts above the dock (pwa-parity S7)', () => {
  const QUEUED = [
    { id: 3, text: 'primero' },
    { id: 4, text: 'segundo' },
  ]

  it('draws the queued prompts with Edit and Drop', () => {
    render(Dock, {
      chat: 'chat-one',
      working: true,
      queued: true,
      queuedCount: 2,
      queuedPrompts: QUEUED,
      language: 'es',
      act: recorder().act,
    })

    expect(screen.getByText('primero')).toBeTruthy()
    expect(screen.getByText('segundo')).toBeTruthy()
    expect(screen.getAllByRole('button', { name: ES.editQueued })).toHaveLength(2)
    expect(screen.getAllByRole('button', { name: ES.dropQueued })).toHaveLength(2)
  })

  it('takes a queued prompt out into the draft on Edit', async () => {
    const { act, seen } = recorder({ ok: true, queued: false, stopped: false, text: 'primero' })
    render(Dock, {
      chat: 'chat-one',
      working: true,
      queued: true,
      queuedCount: 2,
      queuedPrompts: QUEUED,
      language: 'es',
      act,
    })

    await fireEvent.click(screen.getAllByRole('button', { name: ES.editQueued })[0])
    await settle()

    expect(seen).toEqual([{ kind: 'queueTake', chat: 'chat-one', id: 3 }])
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('primero')
  })

  it('drops a queued prompt on Drop and never touches the draft', async () => {
    const { act, seen } = recorder()
    render(Dock, {
      chat: 'chat-one',
      working: true,
      queued: true,
      queuedCount: 2,
      queuedPrompts: QUEUED,
      language: 'es',
      act,
    })

    await fireEvent.click(screen.getAllByRole('button', { name: ES.dropQueued })[1])
    await settle()

    expect(seen).toEqual([{ kind: 'queueDrop', chat: 'chat-one', id: 4 }])
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
  })

  it('shows the refusal sentence when the take is refused and keeps the text box empty', async () => {
    const { act } = recorder({ ok: false, failure: 'gone', status: 404 })
    render(Dock, {
      chat: 'chat-one',
      working: true,
      queued: true,
      queuedCount: 2,
      queuedPrompts: QUEUED,
      language: 'es',
      act,
    })

    await fireEvent.click(screen.getAllByRole('button', { name: ES.editQueued })[0])
    await settle()

    expect(screen.getByRole('status').textContent).toBe(ES.refusals.gone)
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
  })
})

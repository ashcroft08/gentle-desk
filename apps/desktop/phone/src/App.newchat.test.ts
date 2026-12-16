// The shell's new-chat and close-chat wiring (phone-new-chat S1, S5, T3): the +
// beside the bell in Chats, the sheet's known-workspaces read, landing on the new
// chat like a resume, and a closed chat leaving the inbox with its toast.

import '../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { chat, detail, inbox, message, savedView } from '../../src/test-support/phone'
import App from './App.svelte'

const streams = vi.hoisted(
  () =>
    [] as {
      handlers: {
        onSnapshot: (data: string) => void
        onLive: (live: boolean) => void
        onSilent?: (silent: boolean) => void
      }
    }[],
)

vi.mock('./live', () => ({
  browserDeps: () => ({}),
  createStream: (_url: string, handlers: (typeof streams)[number]['handlers']) => {
    streams.push({ handlers })
    return { start: () => {}, stop: () => {}, live: () => false }
  },
}))

const wire = vi.hoisted(() => ({
  answers: new Map<string, unknown>(),
  asked: [] as string[],
}))

vi.mock('./read', async (importOriginal) => {
  const real = await importOriginal<typeof import('./read')>()
  return {
    ...real,
    get: async (url: string) => {
      wire.asked.push(url)
      const answer = wire.answers.get(url)
      if (answer === undefined) return { ok: false, failure: 'network' as const }
      if (answer === 'missing') return { ok: false, failure: 'missing' as const }
      return { ok: true, data: answer }
    },
  }
})

const actions = vi.hoisted(() => ({ seen: [] as unknown[], answers: [] as unknown[] }))

vi.mock('./act', async (importOriginal) => {
  const real = await importOriginal<typeof import('./act')>()
  return {
    ...real,
    perform: async (request: unknown) => {
      actions.seen.push(request)
      return actions.answers.shift()
    },
  }
})

const WORKSPACES = {
  total: 2,
  workspaces: [
    { id: 'a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'gentle-desk' },
    { id: 'b1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'Curriculum' },
  ],
}

beforeEach(() => {
  window.localStorage.clear()
  wire.answers.clear()
  wire.asked.length = 0
  actions.seen.length = 0
  actions.answers.length = 0
  streams.length = 0
  wire.answers.set('api/saved', savedView([], { total: 0, workspaces: [] }))
  wire.answers.set('api/workspaces', WORKSPACES)
})

afterEach(() => {
  cleanup()
  window.location.hash = ''
})

async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

async function mountInbox(chats = [chat('one', { title: 'One chat' })]) {
  window.location.hash = ''
  render(App)
  await settle()
  streams[0]?.handlers.onSnapshot(JSON.stringify(inbox(chats)))
  await settle()
}

describe('the + in the Chats header (A)', () => {
  it('sits beside the bell, is named Nuevo chat, and opens the sheet', async () => {
    await mountInbox()
    const header = document.querySelector('.pwa-top') as HTMLElement
    const names = within(header)
      .getAllByRole('button')
      .map((button) => button.getAttribute('aria-label'))

    expect(names).toEqual(['Avisos: apagados', 'Nuevo chat'])
    const plus = screen.getByRole('button', { name: 'Nuevo chat' })
    expect(plus.classList.contains('pwa-new')).toBe(true)
    expect(plus.getAttribute('aria-haspopup')).toBe('dialog')

    await fireEvent.click(plus)
    await settle()

    expect(screen.getByRole('dialog', { name: 'Nuevo chat' })).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: /^Workspace:/ }))
    await tick()
    expect(screen.getByRole('radio', { name: 'Curriculum' })).toBeTruthy()
  })
})

describe('starting a new chat from the shell', () => {
  it('reads the known workspaces, sends one action and lands on the new chat', async () => {
    actions.answers.push({ ok: true, queued: false, stopped: false, chat: 'new-1', state: 'opened' })
    await mountInbox()

    await fireEvent.click(screen.getByRole('button', { name: 'Nuevo chat' }))
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: /^Workspace:/ }))
    await tick()
    await fireEvent.click(screen.getByRole('radio', { name: 'Curriculum' }))
    await tick()
    await fireEvent.input(screen.getByRole('textbox'), {
      target: { value: 'Revisá por qué no llegan los avisos' },
    })
    await fireEvent.click(screen.getByRole('button', { name: 'Empezar el chat' }))
    await settle()

    expect(wire.asked).toContain('api/workspaces')
    expect(actions.seen).toEqual([
      {
        kind: 'new',
        workspace: WORKSPACES.workspaces[1].id,
        text: 'Revisá por qué no llegan los avisos',
      },
    ])
    expect(window.location.hash).toBe('#/chat/new-1')
    expect(screen.getByText('Chat abierto en la computadora')).toBeTruthy()
  })
})

describe('closing a chat from its row options', () => {
  it('closes an idle chat directly, removes the row and says Chat cerrado', async () => {
    const idle = chat('quiet', { title: 'Curriculum: armar la carta', mark: 'Idle' })
    actions.answers.push({ ok: true, queued: false, stopped: false, chat: idle.id, state: 'closed' })
    await mountInbox([idle])

    const row = screen.getByText(idle.title).closest('.pwa-chat') as HTMLElement
    await fireEvent.click(within(row).getByRole('button', { name: 'Opciones del chat' }))
    await settle()
    expect(screen.getByRole('dialog', { name: idle.title })).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'Cerrar chat' }))
    await settle()

    expect(actions.seen).toEqual([{ kind: 'close', chat: idle.id, force: false }])
    expect(screen.queryByText(idle.title)).toBeNull()
    expect(screen.getByText('Chat cerrado')).toBeTruthy()
  })

  it('asks first for a working chat and closes it with force true', async () => {
    const working = chat('busy', { title: 'Contexto: sigo con gentle-desk…', mark: 'Working' })
    actions.answers.push({
      ok: true,
      queued: false,
      stopped: false,
      chat: working.id,
      state: 'closed',
    })
    await mountInbox([working])

    const row = screen.getByText(working.title).closest('.pwa-chat') as HTMLElement
    await fireEvent.click(within(row).getByRole('button', { name: 'Opciones del chat' }))
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: 'Cerrar chat' }))
    await settle()

    expect(actions.seen).toEqual([])
    expect(screen.getByRole('dialog', { name: '¿Cerrar un chat que está trabajando?' })).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'Detener y cerrar' }))
    await settle()

    expect(actions.seen).toEqual([{ kind: 'close', chat: working.id, force: true }])
    expect(screen.queryByText(working.title)).toBeNull()
    expect(screen.getByText('Chat cerrado')).toBeTruthy()
  })
})

describe('following a chat that was rekeyed', () => {
  it('moves the route to the stored id without a new history entry and clears the band', async () => {
    window.location.hash = '#/chat/new-1'
    const entries = window.history.length
    render(App)
    await settle()
    const stream = streams.at(-1)
    expect(stream).toBeDefined()
    const opened = streams.length
    stream?.handlers.onLive(true)
    await settle()
    expect(document.querySelector('.pwa-band')).toBeNull()

    const stored = 'session:/sessions/fresh.jsonl'
    stream?.handlers.onSnapshot(
      JSON.stringify(
        detail(chat(stored, { title: 'Chat nuevo' }), {
          items: [message('m1', 'User', 'hola'), message('m2', 'Assistant', 'listo')],
        }),
      ),
    )
    await settle()

    expect(window.location.hash).toBe(`#/chat/${encodeURIComponent(stored)}`)
    expect(window.history.length).toBe(entries)
    expect(streams.length).toBe(opened)
    expect(document.querySelector('.pwa-band')).toBeNull()
    expect(screen.getByText('listo')).toBeTruthy()
  })
})

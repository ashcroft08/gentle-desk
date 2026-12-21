// The shell's history wiring (phone-sessions S1, S2, S4, S8): the two reads, the
// chips that narrow both screens, the return that puts the reader back where they
// were, and the landing after a resume.
//
// The stream is mocked away, and so are the wire's two seams (`read.ts` for the
// GETs, `act.ts` for the actions): these cases are about what the SHELL decides -
// when it asks, with which id, and where it goes afterwards.

import '../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  chat,
  detail,
  inbox,
  message,
  savedRow,
  savedThread,
  savedView,
  savedWorkspace,
} from '../../src/test-support/phone'
import App from './App.svelte'

/** The one stream the page would open, kept so a test can ignore it. */
const streams = vi.hoisted(
  () => [] as { handlers: { onSnapshot: (data: string) => void; onLive: (live: boolean) => void } }[],
)

vi.mock('./live', () => ({
  browserDeps: () => ({}),
  createStream: (_url: string, handlers: (typeof streams)[number]['handlers']) => {
    streams.push({ handlers })
    return { start: () => {}, stop: () => {}, live: () => false }
  },
}))

/** What the GETs answer, and every URL the shell asked for. */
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

/** Every action the shell asked for, and what the wire answers next. */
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

const ROWS = [
  savedRow('4f2a', { title: 'Fix the sidebar mark', workspace: 'gentle-desk', message_count: 41 }),
  savedRow('9c1e', { title: 'Diagnose stremio streaming', workspace: 'kuska_soft_web' }),
]

/** The chips the saved list carries: the workspaces that hold saved sessions. */
const CHIPS = [
  savedWorkspace('id-a', 'gentle-desk', { count: 64 }),
  savedWorkspace('id-b', 'kuska_soft_web', { count: 12 }),
]

beforeEach(() => {
  wire.answers.clear()
  wire.asked.length = 0
  actions.seen.length = 0
  actions.answers.length = 0
  streams.length = 0
  wire.answers.set('api/saved', savedView(ROWS, { total: 187, workspaces: CHIPS }))
})

afterEach(() => {
  cleanup()
  window.location.hash = ''
})

/** Lets a read's continuation, the effect it schedules and Svelte's update land. */
async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

describe("the history's reads", () => {
  it('asks the server for the saved list once, on its own route, and never per push', async () => {
    window.location.hash = '#/history'
    render(App)
    await settle()

    expect(wire.asked).toEqual(['api/saved'])
    // …and a stream event on a chat screen would not ask again: the list is read
    // by the ROUTE, not by a snapshot (S6).
    expect(screen.getByRole('heading', { name: 'Historial' })).toBeTruthy()
    expect(screen.getByText('187 conversaciones en total')).toBeTruthy()
    expect(screen.getByText('Fix the sidebar mark')).toBeTruthy()
  })

  it('asks with the chip that is on, and never filters the rows on the phone', async () => {
    // S8: the filter is the SERVER's, because filtering the 50 most recent rows on
    // the phone would hide the older sessions of the very workspace being looked
    // for.
    window.location.hash = '#/history'
    render(App)
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: /^gentle-desk/ }))
    await settle()

    expect(wire.asked).toEqual(['api/saved', 'api/saved?workspace=id-a'])
  })

  it('searches over every stored session on the server once the typing settles', async () => {
    window.location.hash = '#/history'
    render(App)
    await settle()
    wire.answers.set('api/saved?q=wallpaper', savedView([ROWS[1]], { total: 1, workspaces: CHIPS }))

    const search = screen.getByRole('searchbox', { name: 'Buscar conversaciones\u2026' })
    await fireEvent.input(search, { target: { value: 'wallpaper' } })
    await new Promise((resolve) => setTimeout(resolve, 300))
    await settle()

    expect(wire.asked).toContain('api/saved?q=wallpaper')
    expect(screen.getByText('Diagnose stremio streaming')).toBeTruthy()
    expect(screen.queryByText('Fix the sidebar mark')).toBeNull()
  })

  it('asks the next page with the offset of the rows on screen and appends it', async () => {
    const many = Array.from({ length: 50 }, (_unused, index) =>
      savedRow(`r${index}`, { title: `Row ${index}` }),
    )
    wire.answers.set('api/saved', savedView(many, { total: 51, workspaces: CHIPS }))
    wire.answers.set(
      'api/saved?offset=50',
      savedView([savedRow('r50', { title: 'Row 50' })], { total: 51, workspaces: CHIPS }),
    )
    window.location.hash = '#/history'
    render(App)
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: 'Ver m\u00e1s' }))
    await settle()

    expect(wire.asked).toContain('api/saved?offset=50')
    expect(screen.getByText('Row 50')).toBeTruthy()
    expect(screen.getByText('Row 0')).toBeTruthy()
  })

  it('leaving history resets the search and asks the whole list again (S3)', async () => {
    window.location.hash = '#/history'
    render(App)
    await settle()
    await fireEvent.input(screen.getByRole('searchbox', { name: 'Buscar conversaciones\u2026' }), {
      target: { value: 'wall' },
    })
    await new Promise((resolve) => setTimeout(resolve, 300))
    await settle()
    expect(wire.asked).toContain('api/saved?q=wall')

    window.location.hash = '#/'
    await settle()
    window.location.hash = '#/history'
    await settle()

    expect((screen.getByRole('searchbox') as HTMLInputElement).value).toBe('')
    expect(wire.asked[wire.asked.length - 1]).toBe('api/saved')
  })

  it('loadMore stops when a page adds nothing new and hides at rows>=total (S3)', async () => {
    const many = Array.from({ length: 50 }, (_unused, index) =>
      savedRow(`r${index}`, { title: `Row ${index}` }),
    )
    wire.answers.set('api/saved', savedView(many, { total: 52, workspaces: CHIPS }))
    wire.answers.set(
      'api/saved?offset=50',
      savedView([savedRow('r0', { title: 'Row 0' })], { total: 52 }),
    )
    window.location.hash = '#/history'
    render(App)
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: 'Ver m\u00e1s' }))
    await settle()

    expect(wire.asked.filter((url) => url.includes('offset=50'))).toHaveLength(1)
    expect(screen.queryByRole('button', { name: 'Ver m\u00e1s' })).toBeNull()
    cleanup()

    wire.answers.set('api/saved', savedView(many, { total: 50, workspaces: CHIPS }))
    window.location.hash = '#/history'
    render(App)
    await settle()
    expect(screen.queryByRole('button', { name: 'Ver m\u00e1s' })).toBeNull()
  })

  it('reads one stored session by the opaque id the address carries', async () => {
    wire.answers.set('api/session?id=4f2a', savedThread(ROWS[0], { items: [message('m1', 'User', 'hola')] }))
    window.location.hash = '#/history/4f2a'
    render(App)
    await settle()

    expect(wire.asked).toContain('api/session?id=4f2a')
    expect(screen.getByRole('heading', { name: 'Fix the sidebar mark' })).toBeTruthy()
    // The line under the title: the label and the last time it moved.
    expect(screen.getByText('gentle-desk \u00b7 última vez hace 3 d')).toBeTruthy()
    expect(screen.getByText('Vista rápida \u00b7 Últimos turnos')).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'Cargar anteriores' })).toBeNull()
    expect(screen.getByText('hola')).toBeTruthy()
  })

  it('asks an older page of the transcript with the rows already loaded and prepends it (S4)', async () => {
    wire.answers.set(
      'api/session?id=4f2a',
      savedThread(ROWS[0], { items: [message('m2', 'Assistant', 'dos')], more: true }),
    )
    wire.answers.set(
      'api/session?id=4f2a&before=1',
      savedThread(ROWS[0], { items: [message('m1', 'User', 'uno')], more: false }),
    )
    window.location.hash = '#/history/4f2a'
    render(App)
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: 'Cargar anteriores' }))
    await settle()

    expect(wire.asked).toContain('api/session?id=4f2a&before=1')
    expect(screen.getByText('uno')).toBeTruthy()
    expect(screen.getByText('dos')).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'Cargar anteriores' })).toBeNull()
  })

  it('says an unreadable session cannot be previewed here, with the full-chat action', async () => {
    wire.answers.set('api/session?id=4f2a', savedThread(ROWS[0], { state: 'Unreadable' }))
    window.location.hash = '#/history/4f2a'
    render(App)
    await settle()

    expect(screen.getByText('No se puede previsualizar aquí')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Cargar chat completo' })).toBeTruthy()
    expect(screen.queryByText('Vista rápida \u00b7 Últimos turnos')).toBeNull()
    expect(screen.getByRole('textbox')).toBeTruthy()
  })

  it('says a session that left the computer is gone, with the way back', async () => {
    wire.answers.set('api/session?id=4f2a', 'missing')
    window.location.hash = '#/history/4f2a'
    render(App)
    await settle()

    expect(screen.getByText('Esa sesión ya no está en tu computadora')).toBeTruthy()
    // The ghost action under the block, beside the header's own arrow.
    expect(screen.getAllByRole('button', { name: 'Volver al historial' }).length).toBeGreaterThan(0)
  })
})

describe('the inbox and its one row', () => {
  it("carries the filter's real total and opens the history", async () => {
    const stream = (await mountInbox())[0]
    stream.handlers.onSnapshot(JSON.stringify(inbox([chat('one')])))
    await settle()

    const row = screen.getByRole('button', { name: 'Abrir el historial, 187 conversaciones' })
    expect(row).toBeTruthy()

    await fireEvent.click(row)
    await settle()

    expect(window.location.hash).toBe('#/history')
  })
})

describe('the notifications bell in the shell (T9)', () => {
  it('draws no notifications card in Chats', async () => {
    const stream = (await mountInbox())[0]
    stream.handlers.onSnapshot(JSON.stringify(inbox([chat('one')])))
    await settle()

    expect(document.querySelector('.pwa-offer')).toBeNull()
    expect(screen.queryByText('Avisos con la app cerrada')).toBeNull()
  })

  it('draws the bell on the inbox route and nowhere else', async () => {
    const stream = (await mountInbox())[0]
    stream.handlers.onSnapshot(JSON.stringify(inbox([chat('one')])))
    await settle()
    expect(screen.getByRole('button', { name: 'Avisos: apagados' })).toBeTruthy()

    cleanup()
    window.location.hash = '#/history'
    render(App)
    await settle()
    expect(screen.queryByRole('button', { name: /^(Avisos|Notifications):/ })).toBeNull()
  })
})

describe('coming back from a session', () => {
  it('keeps the chip, the position and the focus on the row that was opened', async () => {
    wire.answers.set('api/session?id=9c1e', savedThread(ROWS[1]))
    window.location.hash = '#/history'
    render(App)
    await settle()

    // The reader filters, opens a row, and comes back.
    await fireEvent.click(screen.getByRole('button', { name: /^gentle-desk/ }))
    await settle()
    wire.answers.set('api/saved?workspace=id-a', savedView(ROWS, { total: 64, workspaces: CHIPS }))
    await fireEvent.click(screen.getByRole('button', { name: /^gentle-desk/ }))
    await settle()

    await fireEvent.click(screen.getByText('Diagnose stremio streaming'))
    await settle()
    expect(window.location.hash).toBe('#/history/9c1e')

    const back = screen.getAllByRole('button', { name: 'Volver al historial' })
    await fireEvent.click(back[back.length - 1])
    await settle()

    expect(window.location.hash).toBe('#/history')
    // The chip is still the one that was on…
    expect(screen.getByRole('button', { name: /^gentle-desk/ }).getAttribute('aria-pressed')).toBe(
      'true',
    )
    // …and the row that was opened has the focus back (S8).
    expect(document.activeElement?.getAttribute('data-row')).toBe('9c1e')
  })
})

describe('the landing after a resume', () => {
  beforeEach(() => {
    wire.answers.set('api/session?id=4f2a', savedThread(ROWS[0]))
    window.location.hash = '#/history/4f2a'
  })

  it('goes to the chat that was opened and says the message was delivered', async () => {
    actions.answers.push(
      { ok: true, queued: false, stopped: false, chat: 'session:4f2a', state: 'opened' },
      { ok: true, queued: false, stopped: false },
    )
    render(App)
    await settle()

    await fireEvent.input(screen.getByRole('textbox'), { target: { value: 'Ahora probá con 1200 px' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(actions.seen).toEqual([
      { kind: 'continue', session: '4f2a' },
      { kind: 'send', chat: 'session:4f2a', text: 'Ahora probá con 1200 px' },
    ])
    expect(window.location.hash).toBe(`#/chat/${encodeURIComponent('session:4f2a')}`)
    expect(screen.getByText('Se abrió en tu computadora y tu mensaje se envió')).toBeTruthy()
  })

  it('goes to the chat without an already-open notice when the session was open already', async () => {
    actions.answers.push({ ok: true, queued: false, stopped: false, chat: 'session:4f2a', state: 'already_open' })
    render(App)
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: 'Cargar todo' }))
    await settle()

    expect(actions.seen).toEqual([{ kind: 'continue', session: '4f2a' }])
    expect(window.location.hash).toBe(`#/chat/${encodeURIComponent('session:4f2a')}`)
    expect(screen.queryByText('Ya estaba abierta')).toBeNull()
    expect(screen.queryByText('It was already open')).toBeNull()
    expect(document.querySelector('.pwa-said')).toBeNull()
    expect(document.querySelector('.pwa-toast')).toBeNull()
  })

  it('draws no notice when Cargar todo only opens the session', async () => {
    actions.answers.push({ ok: true, queued: false, stopped: false, chat: 'session:4f2a', state: 'opened' })
    render(App)
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: 'Cargar todo' }))
    await settle()

    expect(actions.seen).toEqual([{ kind: 'continue', session: '4f2a' }])
    expect(screen.queryByText('Ya estaba abierta')).toBeNull()
    expect(document.querySelector('.pwa-said')).toBeNull()
    expect(screen.getByText('Cargando conversación...')).toBeTruthy()
  })

  it('keeps the history row title and draws the loading screen until the chat rows are loaded', async () => {
    actions.answers.push({ ok: true, queued: false, stopped: false, chat: 'session:4f2a', state: 'opened' })
    render(App)
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: 'Cargar todo' }))
    await settle()

    expect(screen.getByRole('heading', { name: 'Fix the sidebar mark' })).toBeTruthy()
    expect(screen.getByText('gentle-desk \u00b7 última vez hace 3 d')).toBeTruthy()
    expect(screen.getByText('Cargando conversación...')).toBeTruthy()
    expect(document.querySelector('[aria-busy="true"]')).toBeTruthy()
    expect(screen.queryByText('Este chat todavía no tiene nada que mostrar')).toBeNull()

    const stream = streams.at(-1)
    expect(stream).toBeDefined()
    stream?.handlers.onSnapshot(
      JSON.stringify(
        detail(chat('session:4f2a', { title: 'Fix the sidebar mark' }), {
          items: [],
          rows_loaded: false,
        }),
      ),
    )
    await settle()

    expect(screen.getByText('Cargando conversación...')).toBeTruthy()
    expect(screen.queryByText('Este chat todavía no tiene nada que mostrar')).toBeNull()

    stream?.handlers.onSnapshot(
      JSON.stringify(
        detail(chat('session:4f2a', { title: 'Fix the sidebar mark' }), {
          items: [],
          rows_loaded: true,
        }),
      ),
    )
    await settle()

    expect(screen.queryByText('Cargando conversación...')).toBeNull()
    expect(screen.getByText('Este chat todavía no tiene nada que mostrar')).toBeTruthy()
  })
})

/** Mounts the app on the inbox and answers with the stream it opened. */
async function mountInbox(): Promise<(typeof streams)[number][]> {
  window.location.hash = ''
  render(App)
  await settle()
  return streams
}

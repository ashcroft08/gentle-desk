// The conversation screen's tab switches (phone-tab-keep S1, S2, T1; pwa-parity
// S9, S10, S11): Chat, Tareas, Agentes, Panel, Archivos and Perfil are views of ONE
// open chat, so switching between them keeps the held snapshot, the stream and the
// header, and leaves every view's rendered body mounted. Only another route move
// drops the snapshot and reopens.

import '../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { agent, agents, chat, detail, inbox, message, todoItem, todoView } from '../../src/test-support/phone'
import App from './App.svelte'

const streams = vi.hoisted(
  () =>
    [] as {
      url: string
      started: boolean
      stopped: boolean
      handlers: {
        onSnapshot: (data: string) => void
        onLive: (live: boolean) => void
        onSilent?: (silent: boolean) => void
      }
    }[],
)

vi.mock('./live', () => ({
  browserDeps: () => ({}),
  createStream: (url: string, handlers: (typeof streams)[number]['handlers']) => {
    const stream = { url, started: false, stopped: false, handlers }
    streams.push(stream)
    return {
      start: () => {
        stream.started = true
      },
      stop: () => {
        stream.stopped = true
      },
      live: () => false,
    }
  },
}))

const wire = vi.hoisted(() => ({ answers: new Map<string, unknown>() }))

vi.mock('./read', async (importOriginal) => {
  const real = await importOriginal<typeof import('./read')>()
  return {
    ...real,
    get: async (url: string) => {
      const answer = wire.answers.get(url)
      if (answer === undefined) return { ok: false, failure: 'network' as const }
      return { ok: true, data: answer }
    },
  }
})

const ROW = chat('chat-one', { title: 'Postulaciones trabajo', workspace: 'Curriculum' })
const TASKS = agents(
  [
    agent('h1', { status: 'Running', title: 'Adjuntos: T5', status_label: 'running' }),
    agent('h2', { status: 'Queued', title: 'Adjuntos: T6' }),
    agent('h3', { status: 'Done', title: 'Adjunto: T2' }),
  ],
  { total: 3, running: 1, queued: 1, finished: 1, ended_at: null },
)
const ITEMS = [message('m1', 'User', 'como pdf'), message('m2', 'Assistant', 'Listo')]
const TODO = todoView({
  items: [
    todoItem(1, { title: 'Read it', mark: 'done' }),
    todoItem(2, { title: 'Wire it', mark: 'in-progress', note: 'the channel' }),
  ],
  current: 'Wire it',
  done: 1,
  total: 5,
  open: 4,
  truncated: false,
})

function snapshot(row = ROW, items = ITEMS, tasks = TASKS, todo = TODO): string {
  return JSON.stringify(
    detail(row, {
      items,
      agents: tasks,
      todo,
      changes: {
        roots: [{ label: 'gentle-desk' }],
        files: [{ path: 'phone/src/views.ts', mark: 'modified', added: 2, deleted: 1 }],
        count: 1,
        added: 2,
        deleted: 1,
        truncated: false,
        counts_pending: false,
      },
      jobs: { jobs: [] },
      review: {
        effective: 'disabled',
        source: 'default',
        clone: 'unset',
        global: 'unset',
        label: 'Sin revisión',
        state: 'idle',
      },
    }),
  )
}

beforeEach(() => {
  streams.length = 0
  wire.answers.clear()
  wire.answers.set(`api/tree?workspace=${ROW.workspace_id}`, {
    files: ['README.md', 'phone/src/views.ts'],
    truncated: false,
  })
  window.location.hash = '#/chat/chat-one'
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

async function mountChat() {
  const view = render(App)
  await settle()
  const stream = streams.at(-1)
  expect(stream).toBeDefined()
  const opened = streams.length
  stream?.handlers.onLive(true)
  stream?.handlers.onSnapshot(snapshot())
  await settle()
  return { view, stream: stream!, opened }
}

async function tab(name: string): Promise<void> {
  await fireEvent.click(screen.getByRole('tab', { name }))
  await settle()
}

function chatHeader(): { title: string; context: string | null; status: string | null } {
  return {
    title: screen.getByRole('heading', { level: 1 }).textContent?.trim() ?? '',
    context: screen.getByText('Curriculum \u00b7 Claude Sonnet 5.5').textContent,
    status: document.querySelector('.pwa-online')?.textContent?.trim() ?? null,
  }
}

function tabLabels(): string[] {
  return screen.getAllByRole('tab').map((entry) => entry.textContent?.trim() ?? '')
}

describe('a chat tab switch keeps the chat (S1, S2)', () => {
  it('keeps the header, the snapshot, the counts and the stream while the body and hash follow the view', async () => {
    const { stream, opened } = await mountChat()
    const before = chatHeader()
    expect(before).toEqual({
      title: 'Postulaciones trabajo',
      context: 'Curriculum \u00b7 Claude Sonnet 5.5',
      status: 'En línea',
    })
    expect(tabLabels()).toEqual(['Chat', 'Tareas 1/5', 'Agentes 3', 'Panel', 'Archivos', 'Perfil'])

    await tab('Tareas 1/5')
    expect(window.location.hash).toBe('#/chat/chat-one/tasks')
    expect(chatHeader()).toEqual(before)
    expect(tabLabels()).toEqual(['Chat', 'Tareas 1/5', 'Agentes 3', 'Panel', 'Archivos', 'Perfil'])
    expect(screen.getByRole('progressbar', { name: '1 de 5' })).toBeTruthy()
    expect(screen.getByText('Read it')).toBeTruthy()
    expect(document.querySelector('.pwa-task-current')?.textContent).toContain('Wire it')
    expect(streams).toHaveLength(opened)
    expect(stream.stopped).toBe(false)

    await tab('Agentes 3')
    expect(window.location.hash).toBe('#/chat/chat-one/agents')
    expect(chatHeader()).toEqual(before)
    expect(tabLabels()).toEqual(['Chat', 'Tareas 1/5', 'Agentes 3', 'Panel', 'Archivos', 'Perfil'])
    expect(screen.getByRole('heading', { name: 'En marcha' })).toBeTruthy()
    expect(streams).toHaveLength(opened)
    expect(stream.stopped).toBe(false)

    await tab('Panel')
    expect(window.location.hash).toBe('#/chat/chat-one/panel')
    expect(chatHeader()).toEqual(before)
    expect(tabLabels()).toEqual(['Chat', 'Tareas 1/5', 'Agentes 3', 'Panel', 'Archivos', 'Perfil'])
    expect(screen.getByRole('heading', { name: 'Cambios' })).toBeTruthy()
    expect(screen.getByText('phone/src/views.ts')).toBeTruthy()
    expect(screen.getByText('Sin trabajos')).toBeTruthy()
    expect(streams).toHaveLength(opened)
    expect(stream.stopped).toBe(false)

    await tab('Archivos')
    expect(window.location.hash).toBe('#/chat/chat-one/files')
    expect(chatHeader()).toEqual(before)
    expect(tabLabels()).toEqual(['Chat', 'Tareas 1/5', 'Agentes 3', 'Panel', 'Archivos', 'Perfil'])
    expect(screen.getByText('README.md')).toBeTruthy()
    expect(streams).toHaveLength(opened)
    expect(stream.stopped).toBe(false)

    await tab('Perfil')
    expect(window.location.hash).toBe('#/chat/chat-one/profile')
    expect(chatHeader()).toEqual(before)
    expect(tabLabels()).toEqual(['Chat', 'Tareas 1/5', 'Agentes 3', 'Panel', 'Archivos', 'Perfil'])
    expect(document.querySelector('.pwa-profile')).toBeTruthy()
    expect(streams).toHaveLength(opened)
    expect(stream.stopped).toBe(false)

    await tab('Chat')
    expect(window.location.hash).toBe('#/chat/chat-one')
    expect(chatHeader()).toEqual(before)
    expect(screen.getByRole('textbox')).toBeTruthy()
    expect(streams).toHaveLength(opened)
    expect(stream.stopped).toBe(false)
  })

  it('keeps every view rendered across tab switches, with its DOM and scroll position', async () => {
    const { view, stream } = await mountChat()
    const container = view.container
    const thread = container.querySelector('.pwa-thread') as HTMLElement
    const scroller = container.querySelector('.pwa-scroll') as HTMLElement
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    const tasksCard = container.querySelector('.pwa-task-sum') as HTMLElement
    const agentCard = container.querySelector('[data-agent-id="h1"]') as HTMLElement
    const panelCard = container.querySelector('.pwa-panel') as HTMLElement
    const filesCard = container.querySelector('.pwa-files') as HTMLElement
    const profileCard = container.querySelector('.pwa-profile') as HTMLElement
    expect(thread && scroller && box && tasksCard && agentCard && panelCard && filesCard && profileCard).toBeTruthy()
    scroller.scrollTop = 140

    await tab('Tareas 1/5')
    expect(thread.isConnected).toBe(true)
    expect(thread.closest('.pwa-view')?.hasAttribute('hidden')).toBe(true)
    expect(tasksCard.closest('.pwa-view')?.hasAttribute('hidden')).toBe(false)
    expect(scroller.scrollTop).toBe(140)

    await tab('Agentes 3')
    expect(agentCard.closest('.pwa-view')?.hasAttribute('hidden')).toBe(false)
    expect(thread.closest('.pwa-view')?.hasAttribute('hidden')).toBe(true)

    await tab('Panel')
    expect(panelCard.closest('.pwa-view')?.hasAttribute('hidden')).toBe(false)
    expect(agentCard.closest('.pwa-view')?.hasAttribute('hidden')).toBe(true)
    expect(thread.closest('.pwa-view')?.hasAttribute('hidden')).toBe(true)

    await tab('Archivos')
    expect(filesCard.closest('.pwa-view')?.hasAttribute('hidden')).toBe(false)
    expect(panelCard.closest('.pwa-view')?.hasAttribute('hidden')).toBe(true)
    expect(thread.closest('.pwa-view')?.hasAttribute('hidden')).toBe(true)

    await tab('Perfil')
    expect(profileCard.closest('.pwa-view')?.hasAttribute('hidden')).toBe(false)
    expect(filesCard.closest('.pwa-view')?.hasAttribute('hidden')).toBe(true)
    expect(thread.closest('.pwa-view')?.hasAttribute('hidden')).toBe(true)

    await tab('Chat')
    expect(container.querySelector('.pwa-thread')).toBe(thread)
    expect(container.querySelector('.pwa-scroll')).toBe(scroller)
    expect(screen.getByRole('textbox')).toBe(box)
    expect(scroller.scrollTop).toBe(140)
    expect(thread.closest('.pwa-view')?.hasAttribute('hidden')).toBe(false)
    expect(stream.stopped).toBe(false)
  })
})

describe('other route moves still drop and reopen', () => {
  it('drops the snapshot, reopens the stream and evicts the draft when moving to another chat', async () => {
    const { view, stream: first, opened } = await mountChat()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'solo para chat-one' } })
    await settle()

    window.location.hash = '#/chat/chat-two'
    window.dispatchEvent(new HashChangeEvent('hashchange'))
    await settle()

    expect(first.stopped).toBe(true)
    expect(streams).toHaveLength(opened + 1)
    expect(streams.at(-1)?.url).toContain('chat-two')
    expect(screen.queryByText('Postulaciones trabajo')).toBeNull()
    expect(view.container.querySelector('[aria-busy="true"]')).toBeTruthy()

    streams.at(-1)?.handlers.onSnapshot(
      snapshot(chat('chat-two', { title: 'Otra conversación', workspace: 'Curriculum' })),
    )
    await settle()
    expect(screen.getByRole('heading', { name: 'Otra conversación' })).toBeTruthy()

    window.location.hash = '#/chat/chat-one'
    window.dispatchEvent(new HashChangeEvent('hashchange'))
    await settle()
    expect(streams).toHaveLength(opened + 2)
    streams.at(-1)?.handlers.onSnapshot(snapshot())
    await settle()
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
  })

  it('drops the inbox snapshot and opens the chat stream when entering a chat', async () => {
    window.location.hash = ''
    render(App)
    await settle()
    const inboxStream = streams.at(-1)
    expect(inboxStream).toBeDefined()
    inboxStream?.handlers.onLive(true)
    inboxStream?.handlers.onSnapshot(
      JSON.stringify(inbox([chat('chat-one', { title: 'Postulaciones trabajo' })])),
    )
    await settle()
    const opened = streams.length

    await fireEvent.click(screen.getByText('Postulaciones trabajo'))
    await settle()

    expect(inboxStream?.stopped).toBe(true)
    expect(streams).toHaveLength(opened + 1)
    expect(streams.at(-1)?.url).toContain('chat-one')
  })
})

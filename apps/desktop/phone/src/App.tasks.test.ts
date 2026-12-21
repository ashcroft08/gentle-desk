// The conversation screen's tabs on the phone (phone-redesign T3, S1-S4;
// pwa-parity S9): the header's online chip, the segmented Chat | Tareas |
// Agentes | Panel control, the Tareas card, and the composer footer that only the
// Chat tab draws.

import '../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { agent, agents, chat, detail, inbox, message, todoItem, todoView } from '../../src/test-support/phone'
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

const ROW = chat('chat-one', { title: 'Postulaciones trabajo', workspace: 'Curriculum' })

const TASKS = agents(
  [
    agent('h1', {
      status: 'Running',
      title: 'Adjuntos: T5 verificador de seguridad independiente',
      status_label: 'running',
      last_step: 'bash \u00b7 verificando',
    }),
    agent('h2', { status: 'Queued', title: 'Adjuntos: T6 release' }),
    agent('h3', { status: 'Queued', title: 'Fix Uso sin commandcode' }),
    agent('h4', { status: 'Waiting', title: 'Fase de interfaz' }),
    agent('h5', { status: 'Waiting', title: 'Flake de puertos' }),
    agent('h6', { status: 'Done', title: 'Adjuntos: T2 im\u00e1genes' }),
    agent('h7', { status: 'Failed', title: 'Adjuntos: T3 documentos' }),
  ],
  { total: 7, running: 1, queued: 2, waiting: 2, finished: 2, ended_at: null },
)

const TODO = todoView({
  items: [
    todoItem(1, { title: 'Leer el contrato', mark: 'done' }),
    todoItem(2, { title: 'Dibujar el tablist', mark: 'in-progress', note: 'el tablist' }),
    todoItem(3, { title: 'Escribir las pruebas', mark: 'pending' }),
    todoItem(4, { title: 'Esperar revisi�n', mark: 'blocked', note: 'falta el visto bueno' }),
    todoItem(5, { title: 'Publicar', mark: 'dropped' }),
  ],
  current: 'Dibujar el tablist',
  done: 2,
  total: 5,
  open: 3,
  truncated: false,
})

beforeEach(() => {
  streams.length = 0
  window.location.hash = '#/chat/chat-one'
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  window.location.hash = ''
})

async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

function snapshotText(): string {
  return JSON.stringify(
    detail(ROW, {
      items: [message('m1', 'User', 'como pdf'), message('m2', 'Assistant', 'Listo')],
      agents: TASKS,
      todo: TODO,
    }),
  )
}

async function pushSnapshot(): Promise<void> {
  const stream = streams.at(-1)
  expect(stream).toBeDefined()
  stream?.handlers.onLive(true)
  stream?.handlers.onSnapshot(snapshotText())
  await settle()
}

async function mountChat() {
  render(App)
  await settle()
  await pushSnapshot()
}

async function switchTab(name: string): Promise<void> {
  await fireEvent.click(screen.getByRole('tab', { name }))
  await settle()
  // A tab is a view of the same chat: the held snapshot and stream stay, so no
  // fresh snapshot is needed for the new view to draw.
}

describe('the conversation screen (T3)', () => {
  it('draws the header chip, the six tabs and their badges', async () => {
    await mountChat()

    expect(screen.getByRole('heading', { name: 'Postulaciones trabajo' })).toBeTruthy()
    expect(screen.getByText('En línea')).toBeTruthy()
    const tabs = screen.getAllByRole('tab')
    expect(tabs.map((tab) => tab.textContent?.trim())).toEqual(['Chat', 'Tareas 2/5', 'Agentes 7', 'Panel', 'Archivos', 'Perfil'])
    expect(tabs[0].getAttribute('aria-selected')).toBe('true')
  })

  it('switches to Tareas, draws the compact card and hides the composer', async () => {
    await mountChat()
    expect(screen.getByRole('textbox')).toBeTruthy()

    await switchTab('Tareas 2/5')

    expect(window.location.hash).toBe('#/chat/chat-one/tasks')
    expect(screen.getByText('2 de 5')).toBeTruthy()
    expect(screen.getByRole('progressbar', { name: '2 de 5' })).toBeTruthy()
    expect(document.querySelector('.pwa-task-counts')?.textContent?.trim()).toBe(
      '1 en curso · 2 pendientes · 1 completada',
    )
    expect(screen.getByRole('heading', { name: 'En curso' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Pendientes' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Completadas' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Descartadas' })).toBeTruthy()
    expect(document.querySelector('[data-group="in-progress"]')?.textContent).toContain(
      'Dibujar el tablist',
    )
    expect(screen.getByText('Leer el contrato')).toBeTruthy()
    expect(screen.getByText('el tablist')).toBeTruthy()
    expect(screen.queryByRole('textbox')).toBeNull()

    await switchTab('Chat')
    expect(window.location.hash).toBe('#/chat/chat-one')
    expect(screen.getByRole('textbox')).toBeTruthy()
  })

  it('opens the agent cards from the Agentes tab', async () => {
    await mountChat()

    await switchTab('Agentes 7')

    expect(window.location.hash).toBe('#/chat/chat-one/agents')
    expect(screen.getByRole('heading', { name: 'En marcha' })).toBeTruthy()
    expect(screen.queryByRole('textbox')).toBeNull()
  })
})

describe('the settings entry (pwa-parity S11, T13b)', () => {
  it('opens #/settings from the inbox row and the header arrow returns to the inbox', async () => {
    const settingsView = {
      theme: 'dark',
      font: 'system',
      font_size: '100',
      language: 'es',
      notifications: 'when-unfocused',
      terminal: { shell: 'auto', font_size: 13, scrollback: 1000, cursor_blink: true, cursor_style: 'block', right_click: 'smart' },
      editor: { markdown_view: 'preview', font_size: 13, tab_size: 2, word_wrap: false, highlight_limit_kb: 200 },
      account: [],
      phone_push: { enabled: false, devices: [] },
    }
    vi.stubGlobal('fetch', async (url: string) => {
      const body =
        url === 'api/settings'
          ? settingsView
          : { rows: [], total: 0, workspaces: [], chrome: { language: 'es', theme: 'dark' } }
      return { ok: true, status: 200, json: async () => body } as Response
    })
    window.location.hash = ''
    render(App)
    await settle()
    streams.at(-1)?.handlers.onLive(true)
    streams.at(-1)?.handlers.onSnapshot(JSON.stringify(inbox([])))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: 'Abrir los ajustes' }))
    await settle()
    expect(window.location.hash).toBe('#/settings')
    expect(screen.getByRole('heading', { level: 1, name: 'Ajustes' })).toBeTruthy()
    expect(screen.getByRole('region', { name: 'Apariencia' })).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'Volver a los chats' }))
    await settle()
    expect(window.location.hash).toBe('#/')
    expect(screen.getByRole('heading', { level: 1, name: 'Chats' })).toBeTruthy()
  })
})

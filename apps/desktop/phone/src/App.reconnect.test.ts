// The Chats home while the stream is closed (phone-redesign T2, S1, S2):
// the header chip says "Reconectando" instead of "En línea" (and its English
// pair), the empty inbox keeps its centered message, and the workspace pills and
// history entry built in T1 stay on screen.

import '../../src/test-support/dom-env'
import { cleanup, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { chrome, inbox, savedView, savedWorkspace } from '../../src/test-support/phone'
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

beforeEach(() => {
  wire.answers.clear()
  wire.answers.set('api/saved', savedView([], { total: 0, workspaces: [] }))
  streams.length = 0
  window.location.hash = ''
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

function chip(): HTMLElement | null {
  return document.querySelector('.pwa-online')
}

async function mountWith(chats: Parameters<typeof inbox>[0], language: 'es' | 'en') {
  render(App)
  await settle()
  const stream = streams.at(-1)
  expect(stream).toBeDefined()
  stream?.handlers.onSnapshot(
    JSON.stringify(inbox(chats, { chrome: chrome({ language }) })),
  )
  await settle()
  return stream
}

describe('the Chats connection chip while reconnecting', () => {
  it('says Reconectando instead of En línea until the stream opens again', async () => {
    const stream = await mountWith([], 'es')

    expect(chip()?.textContent).toContain('Reconectando')
    expect(chip()?.textContent).not.toContain('En línea')
    expect(chip()?.classList.contains('reconnecting')).toBe(true)
    expect(document.querySelector('.pwa-band')).toBeNull()

    stream?.handlers.onLive(true)
    await settle()
    expect(chip()?.textContent).toContain('En línea')
    expect(chip()?.classList.contains('reconnecting')).toBe(false)

    stream?.handlers.onLive(false)
    await settle()
    expect(chip()?.textContent).toContain('Reconectando')
    expect(chip()?.textContent).not.toContain('En línea')
  })

  it('speaks English for both states and keeps the offline empty message', async () => {
    const stream = await mountWith([], 'en')

    expect(chip()?.textContent).toContain('Reconnecting')
    expect(chip()?.textContent).not.toContain('Online')
    expect(screen.getByText('No chat is open on the computer')).toBeTruthy()

    stream?.handlers.onLive(true)
    await settle()
    expect(chip()?.textContent).toContain('Online')
    expect(chip()?.textContent).not.toContain('Reconnecting')
  })
})

describe('the offline Chats home', () => {
  it('keeps the centered empty message, the workspace pills and the history entry', async () => {
    wire.answers.set(
      'api/saved',
      savedView([], {
        total: 12,
        workspaces: [savedWorkspace('id-a', 'gentle-desk')],
      }),
    )
    await mountWith([], 'es')

    expect(screen.getByText('No hay ningún chat abierto en la computadora')).toBeTruthy()
    expect(screen.queryAllByRole('region')).toEqual([])
    expect(screen.getByRole('button', { name: 'Todos' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'gentle-desk' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Abrir el historial, 12 conversaciones' })).toBeTruthy()
  })
})

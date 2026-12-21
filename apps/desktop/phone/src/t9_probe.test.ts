// Independent verifier probes for pwa-parity T9: panel deep link + design CSS facts.
import '../../src/test-support/dom-env'
import { cleanup, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { chat, detail, message } from '../../src/test-support/phone'
import PHONE_CSS from './phone.css?raw'
import App from './App.svelte'

const streams = vi.hoisted(
  () =>
    [] as {
      url: string
      stopped: boolean
      handlers: { onSnapshot: (data: string) => void; onLive: (live: boolean) => void }
    }[],
)
vi.mock('./live', () => ({
  browserDeps: () => ({}),
  createStream: (url: string, handlers: (typeof streams)[number]['handlers']) => {
    const stream = { url, stopped: false, handlers }
    streams.push(stream)
    return { start: () => {}, stop: () => (stream.stopped = true), live: () => false }
  },
}))

function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const found = new RegExp(`(?:^|\\n)${escaped}\\s*\\{([^}]*)\\}`).exec(sheet)
  return found?.[1] ?? ''
}

async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

afterEach(() => {
  cleanup()
  streams.length = 0
  window.location.hash = ''
})

describe('T9 independent probes', () => {
  it('opens a #/chat/<id>/panel deep link on the Panel tab with the chat stream', async () => {
    window.location.hash = '#/chat/chat-one/panel'
    render(App)
    await settle()
    const liveBefore = streams.filter((stream) => !stream.stopped)
    expect(liveBefore).toHaveLength(1)
    const stream = liveBefore[0]
    expect(stream.url).toContain('api/chat?id=chat-one')
    stream.handlers.onLive(true)
    const row = chat('chat-one', { title: 'Prueba' })
    stream.handlers.onSnapshot(
      JSON.stringify(
        detail(row, {
          items: [message('m1', 'User', 'hola')],
          changes: {
            roots: [{ label: 'probe' }],
            files: [{ path: 'a.ts', mark: 'modified', added: 2, deleted: 1 }],
            count: 1,
            added: 2,
            deleted: 1,
            truncated: false,
            counts_pending: false,
          },
        }),
      ),
    )
    await settle()
    expect(screen.getByRole('tab', { name: 'Panel' }).getAttribute('aria-selected')).toBe('true')
    expect(screen.getByRole('heading', { name: 'Cambios' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Trabajos' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Revisión' })).toBeTruthy()
    expect(window.location.hash).toBe('#/chat/chat-one/panel')
    expect(streams.filter((item) => !item.stopped)).toHaveLength(1)
    expect(stream.stopped).toBe(false)
  })

  it('ticks a running job clock on the Panel tab every second', async () => {
    const START = 1_762_600_000_000
    window.location.hash = '#/chat/chat-one/panel'
    vi.useFakeTimers()
    vi.setSystemTime(START + 90_000)
    try {
      render(App)
      await tick()
      await tick()
      const stream = streams.filter((item) => !item.stopped).at(-1)
      expect(stream).toBeDefined()
      stream?.handlers.onLive(true)
      stream?.handlers.onSnapshot(
        JSON.stringify(
          detail(chat('chat-one', { title: 'Prueba' }), {
            jobs: {
              jobs: [
                {
                  id: 'j1',
                  label: 'cargo test',
                  status: 'running',
                  started_at: START,
                  ended_at: null,
                  exit_code: null,
                },
              ],
            },
          }),
        ),
      )
      await tick()
      await tick()
      const card = (): HTMLElement =>
        document.querySelector('.pwa-panel-job') as HTMLElement
      expect(card().textContent).toContain('dur\u00f3 1m 30s')
      vi.advanceTimersByTime(1000)
      await tick()
      expect(card().textContent).toContain('dur\u00f3 1m 31s')
    } finally {
      vi.useRealTimers()
    }
  })

  it('keeps the tune sheet safe-area padding and a shrinkable single scroll body', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-sheet')).toContain(
      'padding: 12px 16px calc(24px + var(--pwa-bottom))',
    )
    expect(ruleIn(PHONE_CSS, '.pwa-sheet-tune')).toContain('overflow: hidden')
    expect(ruleIn(PHONE_CSS, '.pwa-sheet-tune')).not.toContain('padding')
    expect(ruleIn(PHONE_CSS, '.pwa-sheet-tune > :not(.pwa-tune-body)')).toContain('flex: none')
    const body = ruleIn(PHONE_CSS, '.pwa-tune-body')
    expect(body).toContain('flex: 1 1 auto')
    expect(body).toContain('min-height: 0')
    expect(body).toContain('overflow-y: auto')
    expect(body).toContain('overscroll-behavior: contain')
    expect(ruleIn(PHONE_CSS, '.pwa-tune-body .pwa-wslist')).toContain('max-height: none')
    expect(ruleIn(PHONE_CSS, '.pwa-wslist')).toContain('max-height: 160px')
    expect(ruleIn(PHONE_CSS, '.pwa-scrim')).toContain('z-index: 20')
    expect(ruleIn(PHONE_CSS, '.pwa-sheet')).toContain('z-index: 20')
    expect(ruleIn(PHONE_CSS, '.pwa-dock')).toContain('padding: 8px 12px 6px')
    expect(ruleIn(PHONE_CSS, '.pwa-tune')).toContain('padding: 2px 12px 6px')
    expect(ruleIn(PHONE_CSS, '.pwa-tune-btn')).toContain('min-height: 44px')
  })
})

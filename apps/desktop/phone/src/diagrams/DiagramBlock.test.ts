// The phone's D2 diagram card (pwa-parity S12, T14): the computer draws the SVG
// through its D2 CLI, the phone renders that inline, and a refusal keeps the
// source visible with one sentence and a retry.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Act, ActOutcome, ActRequest, Failure } from '../act'
import { clearDiagramCache, rememberDiagram } from './cache'
import { diagramCopy } from './copy'
import DiagramBlock from './DiagramBlock.svelte'

const EN = diagramCopy('en')
const ES = diagramCopy('es')

async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

function drawn(svg: string): ActOutcome {
  return { ok: true, queued: false, stopped: false, svg }
}

function failed(failure: Failure, status: number | null = null): ActOutcome {
  return { ok: false, failure, status }
}

function recorder(reply: (request: ActRequest, call: number) => ActOutcome | Promise<ActOutcome>) {
  const seen: ActRequest[] = []
  let call = 0
  const act: Act = async (request) => {
    seen.push(request)
    call += 1
    return reply(request, call)
  }
  return { act, seen }
}

beforeEach(() => {
  clearDiagramCache()
  document.documentElement.dataset.theme = 'light'
  document.documentElement.lang = 'en'
})

afterEach(() => {
  cleanup()
  clearDiagramCache()
  delete document.documentElement.dataset.theme
  document.documentElement.lang = ''
  vi.unstubAllGlobals()
})

describe('drawing a diagram', () => {
  it('shows loading, posts source and theme, then renders the returned SVG inline', async () => {
    let resolve: (outcome: ActOutcome) => void = () => {}
    const seen: ActRequest[] = []
    const act: Act = async (request) => {
      seen.push(request)
      return new Promise<ActOutcome>((done) => {
        resolve = done
      })
    }
    const view = render(DiagramBlock, { source: 'a -> b', act })
    await tick()

    expect(screen.getByRole('status').textContent?.trim()).toBe(EN.loading)
    expect(view.container.querySelector('.dg.dg-quiet.pwa-dg')).toBeTruthy()

    resolve(drawn('<svg viewBox="0 0 10 10"><title>state</title></svg>'))
    await settle()

    expect(seen).toEqual([{ kind: 'diagram', source: 'a -> b', theme: 'light' }])
    expect(view.container.querySelector('.pwa-dg-svg svg')).not.toBeNull()
    expect(view.container.querySelector('.pwa-dg-svg svg title')?.textContent).toBe('state')
    expect(screen.queryByText(EN.loading)).toBeNull()
    expect(screen.queryByText('a -> b')).toBeNull()
  })

  it('posts through perform when no act is injected', async () => {
    const calls: { url: string; init?: RequestInit }[] = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      return {
        ok: true,
        status: 200,
        json: async () => ({ ok: true, svg: '<svg class="net"></svg>' }),
      } as Response
    })
    const view = render(DiagramBlock, { source: 'a -> b' })
    await settle()

    expect(calls).toHaveLength(1)
    expect(calls[0].url).toBe('api/diagram')
    expect(calls[0].init?.method).toBe('POST')
    expect(calls[0].init?.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(calls[0].init?.body).toBe('{"source":"a -> b","theme":"light"}')
    expect(view.container.querySelector('.net')).not.toBeNull()
  })
})

describe('a refused diagram keeps its source and says why', () => {
  const SOURCE = 'a [bold] → "ñandú" 🚀\n  b: & <tag>'
  const CASES: [Failure, number | null, string][] = [
    ['unavailable', 424, EN.notInstalled],
    ['refused', 422, EN.renderFailed],
    ['busy', 503, EN.busy],
    ['tooMany', 429, EN.busy],
    ['network', null, EN.network],
  ]

  it.each(CASES)('maps %s (%s) to its sentence, keeps source and offers Retry', async (failure, status, text) => {
    const { act, seen } = recorder(() => failed(failure, status))
    const view = render(DiagramBlock, { source: SOURCE, act })
    await settle()

    expect(screen.getByText(text)).toBeTruthy()
    expect(view.container.querySelector('pre.dg-src code')?.textContent).toBe(SOURCE)
    expect(screen.getByRole('button', { name: EN.retry })).toBeTruthy()
    expect(seen).toEqual([{ kind: 'diagram', source: SOURCE, theme: 'light' }])
  })

  it('retries the failed diagram and bypasses a cached SVG', async () => {
    const { act, seen } = recorder((_request, call) =>
      call === 1 ? failed('unavailable', 424) : drawn('<svg class="fresh"></svg>'),
    )
    const view = render(DiagramBlock, { source: 'a -> b', act })
    await settle()
    expect(screen.getByText(EN.notInstalled)).toBeTruthy()

    rememberDiagram('light', 'a -> b', '<svg class="stale"></svg>')
    await fireEvent.click(screen.getByRole('button', { name: EN.retry }))
    await settle()

    expect(seen).toHaveLength(2)
    expect(seen[1]).toEqual({ kind: 'diagram', source: 'a -> b', theme: 'light' })
    expect(view.container.querySelector('.pwa-dg-svg svg')?.getAttribute('class')).toBe('fresh')
    expect(view.container.querySelector('.stale')).toBeNull()
  })

  it('never calls a 200 without a string svg a success', async () => {
    const replies = [
      { ok: true, queued: false, stopped: false },
      { ok: true, queued: false, stopped: false, svg: 42 },
      { ok: false, failure: 'refused', status: 200 },
    ] as unknown as ActOutcome[]
    for (const [index, outcome] of replies.entries()) {
      const { act } = recorder(() => outcome)
      const view = render(DiagramBlock, { source: `a -> b${index}`, act })
      await settle()

      expect(screen.getByText(EN.renderFailed)).toBeTruthy()
      expect(view.container.querySelector('.pwa-dg-svg')).toBeNull()
      cleanup()
    }
  })
})

describe('theme, cache and lifecycle', () => {
  it('re-posts with the other theme when data-theme changes', async () => {
    const { act, seen } = recorder((request) =>
      drawn(`<svg data-theme="${request.kind === 'diagram' ? request.theme : ''}"></svg>`),
    )
    const view = render(DiagramBlock, { source: 'a -> b', act })
    await settle()
    expect(seen).toHaveLength(1)
    expect(seen[0]).toMatchObject({ theme: 'light' })
    expect(view.container.querySelector('svg')?.getAttribute('data-theme')).toBe('light')

    document.documentElement.dataset.theme = 'dark'
    await vi.waitFor(() => expect(seen).toHaveLength(2))
    await settle()

    expect(seen[1]).toEqual({ kind: 'diagram', source: 'a -> b', theme: 'dark' })
    expect(view.container.querySelector('svg')?.getAttribute('data-theme')).toBe('dark')
  })

  it('re-posts when the system colour preference changes under the system theme', async () => {
    const listeners: (() => void)[] = []
    const media = {
      matches: false,
      media: '(prefers-color-scheme: dark)',
      addEventListener: (_event: string, listener: () => void) => listeners.push(listener),
      removeEventListener: () => {},
    }
    vi.stubGlobal('matchMedia', () => media as unknown as MediaQueryList)
    document.documentElement.dataset.theme = 'system'
    const { act, seen } = recorder((request) =>
      drawn(`<svg data-t="${request.kind === 'diagram' ? request.theme : ''}"></svg>`),
    )
    const view = render(DiagramBlock, { source: 'a -> b', act })
    await settle()
    expect(seen[0]).toMatchObject({ theme: 'light' })

    media.matches = true
    for (const listener of listeners) listener()
    await settle()

    expect(seen).toHaveLength(2)
    expect(seen[1]).toMatchObject({ theme: 'dark' })
    expect(view.container.querySelector('svg')?.getAttribute('data-t')).toBe('dark')
  })

  it('caches both themes and repeated blocks without posting again', async () => {
    const { act, seen } = recorder((request) =>
      drawn(`<svg data-t="${request.kind === 'diagram' ? request.theme : ''}"></svg>`),
    )
    const first = render(DiagramBlock, { source: 'a -> b', act })
    await settle()
    expect(seen).toHaveLength(1)
    first.unmount()

    const second = render(DiagramBlock, { source: 'a -> b', act })
    await settle()
    expect(seen).toHaveLength(1)
    expect(second.container.querySelector('.pwa-dg-svg svg')).not.toBeNull()

    document.documentElement.dataset.theme = 'dark'
    await vi.waitFor(() => expect(seen).toHaveLength(2))
    await settle()
    expect(seen[1]).toMatchObject({ theme: 'dark' })

    document.documentElement.dataset.theme = 'light'
    await settle()
    expect(seen).toHaveLength(2)
    expect(second.container.querySelector('svg')?.getAttribute('data-t')).toBe('light')
  })

  it('ignores a late answer after unmount', async () => {
    const pending: ((outcome: ActOutcome) => void)[] = []
    const act: Act = () =>
      new Promise<ActOutcome>((resolve) => {
        pending.push(resolve)
      })
    const view = render(DiagramBlock, { source: 'a -> b', act })
    await tick()
    expect(pending).toHaveLength(1)

    view.unmount()
    pending[0](drawn('<svg class="late"></svg>'))
    await settle()

    expect(document.querySelector('.late')).toBeNull()
    expect(screen.queryByRole('status')).toBeNull()
  })

  it('keeps the newest theme answer when an older request resolves late', async () => {
    const pending: ((outcome: ActOutcome) => void)[] = []
    const act: Act = () =>
      new Promise<ActOutcome>((resolve) => {
        pending.push(resolve)
      })
    const view = render(DiagramBlock, { source: 'a -> b', act })
    await tick()

    document.documentElement.dataset.theme = 'dark'
    await vi.waitFor(() => expect(pending).toHaveLength(2))
    pending[0](drawn('<svg class="old"></svg>'))
    pending[1](drawn('<svg class="new"></svg>'))
    await settle()

    expect(view.container.querySelector('.new')).not.toBeNull()
    expect(view.container.querySelector('.old')).toBeNull()
  })

  it('words its copy from the language prop or the document language', async () => {
    document.documentElement.lang = 'es-AR'
    const { act } = recorder(() => failed('unavailable', 424))
    render(DiagramBlock, { source: 'a -> b', act })
    await settle()
    expect(screen.getByText(ES.notInstalled)).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.retry })).toBeTruthy()
    cleanup()

    document.documentElement.lang = 'fr'
    render(DiagramBlock, { source: 'a -> c', act, language: 'es' })
    await settle()
    expect(screen.getByText(ES.notInstalled)).toBeTruthy()
    cleanup()

    render(DiagramBlock, { source: 'a -> d', act })
    await settle()
    expect(screen.getByText(EN.notInstalled)).toBeTruthy()
  })
})

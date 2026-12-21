// The conversation's Files tab (pwa-parity S10): the workspace tree, its
// client-side search, and the read-only file viewer (plain text with line
// numbers, markdown, binary and truncated notes), all fetched with GET.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { chat, detail, message, WORKSPACE_ID } from '../../../src/test-support/phone'
import { filesCopy } from '../files/copy'
import Files from './Files.svelte'

const ES = filesCopy('es')
const WS = WORKSPACE_ID

interface Call {
  url: string
  init?: RequestInit
}

let calls: Call[] = []

type Answer = { status?: number; body?: unknown } | Error

function serving(handler: (url: string, index: number) => Answer): void {
  calls = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, init })
    const out = handler(url, calls.length - 1)
    if (out instanceof Error) throw out
    const status = out.status ?? 200
    return {
      ok: status >= 200 && status < 300,
      status,
      json: async () => out.body,
    } as Response
  })
}

const ok = (body: unknown): Answer => ({ body })

const ROW = chat('chat-one', { title: 'Archivos' })

function page(row = ROW, copy = ES) {
  return render(Files, {
    detail: detail(row, { items: [message('m1', 'User', 'hola')] }),
    copy,
    active: true,
  })
}

async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

function file(over: Record<string, unknown> = {}) {
  return {
    path: 'a.ts',
    content: 'one\ntwo\nthree',
    size: 13,
    truncated: false,
    binary: false,
    ...over,
  }
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

describe('the Files tab state when there is nothing to browse', () => {
  it('says this chat has no folder yet and asks nothing', async () => {
    serving(() => ok({ files: [], truncated: false }))
    page(chat('chat-one', { workspace_id: null }))
    await settle()

    expect(screen.getByText(ES.noWorkspace)).toBeTruthy()
    expect(calls).toHaveLength(0)
  })

  it('stays idle while its tab is hidden, then loads once on the workspace', async () => {
    serving((url) => (url.startsWith('api/tree') ? ok({ files: ['a.ts'], truncated: false }) : ok({})))
    const view = render(Files, {
      detail: detail(ROW, { items: [message('m1', 'User', 'hola')] }),
      copy: ES,
      active: false,
    })
    await settle()
    expect(calls).toHaveLength(0)

    await view.rerender({
      detail: detail(ROW, { items: [message('m1', 'User', 'hola')] }),
      copy: ES,
      active: true,
    })
    await settle()
    expect(calls).toHaveLength(1)
    expect(calls[0].url).toBe(`api/tree?workspace=${WS}`)
    expect(calls[0].init?.method ?? 'GET').toBe('GET')
    expect(screen.getByRole('button', { name: 'a.ts' })).toBeTruthy()
  })
})

describe('loading the workspace tree', () => {
  it('shows the loading status while the tree is on its way', async () => {
    let release: () => void = () => {}
    calls = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      await new Promise<void>((resolve) => {
        release = resolve
      })
      return {
        ok: true,
        status: 200,
        json: async () => ({ files: ['a.ts'], truncated: false }),
      } as Response
    })
    page()
    await tick()
    expect(screen.getByText(ES.loading)).toBeTruthy()

    release()
    await settle()
    expect(screen.getByRole('button', { name: 'a.ts' })).toBeTruthy()
  })

  it('shows a network error with a retry that asks the same URL again', async () => {
    let tries = 0
    serving((url) => {
      if (!url.startsWith('api/tree')) return ok({})
      tries += 1
      return tries === 1
        ? new TypeError('Failed to fetch')
        : ok({ files: ['a.ts'], truncated: false })
    })
    page()
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(ES.treeErrors.network)
    await fireEvent.click(screen.getByRole('button', { name: ES.retry }))
    await settle()
    expect(tries).toBe(2)
    expect(calls[1].url).toBe(`api/tree?workspace=${WS}`)
    expect(screen.getByRole('button', { name: 'a.ts' })).toBeTruthy()
  })

  it('reads a refused and a missing answer as their own errors, and reloads when online returns', async () => {
    let tries = 0
    serving(() => {
      tries += 1
      if (tries === 1) return { status: 500, body: null }
      return ok({ files: ['b.ts'], truncated: false })
    })
    page()
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.treeErrors.refused)

    window.dispatchEvent(new Event('online'))
    await settle()
    expect(tries).toBe(2)
    expect(screen.getByRole('button', { name: 'b.ts' })).toBeTruthy()
    cleanup()

    serving(() => ({ status: 404, body: null }))
    page()
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.treeErrors.missing)
  })
})

describe('the file list and its search', () => {
  const FILES = ['README.md', 'src/App.svelte', 'src/panel/Cambios.tsx', 'docs/año.txt']

  it('lists the relative paths flat, notes the cut and filters by case and accents', async () => {
    serving(() => ok({ files: FILES, truncated: true }))
    page()
    await settle()

    for (const path of FILES) {
      expect(screen.getByRole('button', { name: path })).toBeTruthy()
    }
    expect(screen.getByText(ES.truncated)).toBeTruthy()
    expect(screen.getByText(ES.count(4, 4))).toBeTruthy()

    const search = screen.getByRole('searchbox', { name: ES.searchLabel })
    await fireEvent.input(search, { target: { value: 'PANEL' } })
    await tick()
    expect(screen.getByRole('button', { name: 'src/panel/Cambios.tsx' })).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'README.md' })).toBeNull()
    expect(screen.getByText(ES.count(1, 4))).toBeTruthy()

    await fireEvent.input(search, { target: { value: 'ano' } })
    await tick()
    expect(screen.getByRole('button', { name: 'docs/año.txt' })).toBeTruthy()

    await fireEvent.input(search, { target: { value: 'zzz' } })
    await tick()
    expect(screen.getByText(ES.noMatches)).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'README.md' })).toBeNull()
  })

  it('says a folder has no files', async () => {
    serving(() => ok({ files: [], truncated: false }))
    page()
    await settle()

    expect(screen.getByText(ES.empty)).toBeTruthy()
  })
})

describe('the read-only file viewer', () => {
  it('opens a file with line numbers, no editor, and goes back to the list', async () => {
    serving((url) =>
      url.startsWith('api/tree')
        ? ok({ files: ['a.ts', 'b.ts'], truncated: false })
        : url.startsWith('api/file')
          ? ok(file())
          : ok({}),
    )
    page()
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: 'a.ts' }))
    await settle()

    expect(calls.at(-1)?.url).toBe(`api/file?workspace=${WS}&path=a.ts`)
    expect(calls.at(-1)?.init?.method ?? 'GET').toBe('GET')
    expect(screen.getByRole('heading', { name: 'a.ts' })).toBeTruthy()
    expect([...document.querySelectorAll('.pwa-code-row')]).toHaveLength(3)
    expect([...document.querySelectorAll('.pwa-code-n')].map((n) => n.textContent)).toEqual([
      '1',
      '2',
      '3',
    ])
    const code = document.querySelector('.pwa-code')?.textContent ?? ''
    expect(code).toContain('one')
    expect(code).toContain('three')
    expect(screen.queryByRole('textbox')).toBeNull()
    expect(screen.queryByRole('button', { name: /save|guardar/i })).toBeNull()

    await fireEvent.click(screen.getByRole('button', { name: ES.backToFiles }))
    await settle()
    expect(screen.getByRole('button', { name: 'a.ts' })).toBeTruthy()
    expect(screen.queryByRole('heading', { name: 'a.ts' })).toBeNull()
  })

  it('renders a markdown file with the thread markdown renderer', async () => {
    serving((url) =>
      url.startsWith('api/tree')
        ? ok({ files: ['docs/guide.md'], truncated: false })
        : ok(
            file({
              path: 'docs/guide.md',
              content: '# Title\n\nSome **bold** text',
              size: 28,
            }),
          ),
    )
    page()
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: 'docs/guide.md' }))
    await settle()

    expect(screen.getByRole('heading', { name: 'Title' })).toBeTruthy()
    expect(screen.getByText('bold').tagName).toBe('STRONG')
    expect(document.querySelector('.pwa-file-md .md')).toBeTruthy()
    expect(document.querySelector('.pwa-code')).toBeNull()
  })

  it('sanitizes raw html from a markdown file', async () => {
    serving((url) =>
      url.startsWith('api/tree')
        ? ok({ files: ['docs/raw.md'], truncated: false })
        : ok(
            file({
              path: 'docs/raw.md',
              content: '# T\n\n<script>alert(1)</script>\n\n<img src=x onerror=alert(2)>\n\nok',
              size: 70,
            }),
          ),
    )
    page()
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: 'docs/raw.md' }))
    await settle()

    const md = document.querySelector('.pwa-file-md') as HTMLElement
    expect(md).toBeTruthy()
    expect(md.querySelector('script')).toBeNull()
    expect(md.innerHTML).not.toContain('onerror')
    expect(md.textContent).toContain('ok')
  })

  it('notes a binary file instead of drawing its bytes', async () => {
    serving((url) =>
      url.startsWith('api/tree')
        ? ok({ files: ['img.png'], truncated: false })
        : ok(file({ path: 'img.png', content: '', size: 2048, binary: true })),
    )
    page()
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: 'img.png' }))
    await settle()

    expect(screen.getByText(ES.binary)).toBeTruthy()
    expect(document.querySelector('.pwa-code')).toBeNull()
    expect(document.querySelector('.pwa-file-md')).toBeNull()
  })

  it('notes that only the beginning of a large file is shown', async () => {
    serving((url) =>
      url.startsWith('api/tree')
        ? ok({ files: ['big.txt'], truncated: false })
        : ok(file({ path: 'big.txt', content: 'first line', size: 999_999, truncated: true })),
    )
    page()
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: 'big.txt' }))
    await settle()

    expect(screen.getByText(ES.fileTruncated)).toBeTruthy()
    expect(document.querySelector('.pwa-code')?.textContent).toContain('first line')
  })

  it('shows the network and not-found failures and retries the same file', async () => {
    let fileTries = 0
    serving((url) => {
      if (url.startsWith('api/tree')) return ok({ files: ['a.ts'], truncated: false })
      fileTries += 1
      if (fileTries === 1) return new TypeError('Failed to fetch')
      if (fileTries === 2) return { status: 404, body: null }
      return ok(file({ content: 'hola' }))
    })
    page()
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: 'a.ts' }))
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.fileErrors.network)

    await fireEvent.click(screen.getByRole('button', { name: ES.retry }))
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.fileErrors.missing)

    await fireEvent.click(screen.getByRole('button', { name: ES.retry }))
    await settle()
    expect(fileTries).toBe(3)
    expect(document.querySelector('.pwa-code')?.textContent).toContain('hola')
  })

  it('speaks English for the screen words', async () => {
    serving(() => ok({ files: ['README.md'], truncated: false }))
    page(ROW, filesCopy('en'))
    await settle()

    expect(screen.getByRole('searchbox', { name: 'Search files…' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'README.md' })).toBeTruthy()
  })
})

describe('the tree read is keyed to one chat and workspace', () => {
  it('loads once per chat/workspace and drops a stale answer after a chat switch', async () => {
    const pending = new Map<string, (response: Response) => void>()
    calls = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      return new Promise<Response>((resolve) => {
        pending.set(url, resolve)
      })
    })
    const resolveTree = (url: string, files: string[]): void => {
      const done = pending.get(url)
      if (done === undefined) throw new Error(`no pending request for ${url}`)
      done({
        ok: true,
        status: 200,
        json: async () => ({ files, truncated: false }),
      } as Response)
    }
    const first = chat('chat-one', { workspace_id: '11111111111111111111111111111111' })
    const second = chat('chat-two', { workspace_id: '22222222222222222222222222222222' })
    const view = render(Files, {
      detail: detail(first, { items: [message('m1', 'User', 'hola')] }),
      copy: ES,
      active: true,
    })
    await settle()
    expect(calls).toHaveLength(1)
    expect(calls[0].url).toBe(`api/tree?workspace=${first.workspace_id}`)

    await view.rerender({
      detail: detail(first, { items: [message('m2', 'User', 'otro')] }),
      copy: ES,
      active: true,
    })
    await settle()
    expect(calls).toHaveLength(1)

    await view.rerender({
      detail: detail(second, { items: [message('m1', 'User', 'hola')] }),
      copy: ES,
      active: true,
    })
    await settle()
    expect(calls).toHaveLength(2)
    expect(calls[1].url).toBe(`api/tree?workspace=${second.workspace_id}`)

    resolveTree(calls[1].url, ['second.ts'])
    await settle()
    expect(screen.getByRole('button', { name: 'second.ts' })).toBeTruthy()

    resolveTree(calls[0].url, ['first.ts'])
    await settle()
    expect(screen.getByRole('button', { name: 'second.ts' })).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'first.ts' })).toBeNull()
  })
})

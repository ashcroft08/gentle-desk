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

  it('shows the folder tree collapsed, expands folders, notes the cut and filters flat', async () => {
    serving(() => ok({ files: FILES, truncated: true }))
    page()
    await settle()

    const tree = (path: string): HTMLElement =>
      screen.getByRole('button', { name: path }) as HTMLElement
    expect(tree('README.md')).toBeTruthy()
    expect(tree('src').getAttribute('aria-expanded')).toBe('false')
    expect(tree('docs').getAttribute('aria-expanded')).toBe('false')
    expect(screen.queryByRole('button', { name: 'src/App.svelte' })).toBeNull()
    expect(screen.getByText(ES.truncated)).toBeTruthy()
    expect(screen.getByText(ES.count(4, 4))).toBeTruthy()

    await fireEvent.click(tree('src'))
    await settle()
    expect(tree('src').getAttribute('aria-expanded')).toBe('true')
    expect(tree('src/App.svelte')).toBeTruthy()
    expect(tree('src/panel').getAttribute('aria-expanded')).toBe('false')
    await fireEvent.click(tree('src/panel'))
    await settle()
    expect(tree('src/panel/Cambios.tsx')).toBeTruthy()

    await fireEvent.click(tree('src'))
    await settle()
    expect(tree('src').getAttribute('aria-expanded')).toBe('false')
    expect(screen.queryByRole('button', { name: 'src/App.svelte' })).toBeNull()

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
    await fireEvent.click(screen.getByRole('button', { name: 'docs' }))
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
    await fireEvent.click(screen.getByRole('button', { name: 'docs' }))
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

async function settleSearch(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 230))
  await settle()
}

async function openCode(): Promise<void> {
  await fireEvent.click(screen.getByRole('button', { name: ES.modeCode }))
  await tick()
}

function searchBody(over: Record<string, unknown> = {}) {
  return {
    matches: [{ path: 'src/a.ts', line: 3, column: 5, snippet: 'const alpha = 1' }],
    count: 1,
    truncated: false,
    ...over,
  }
}

function searchCalls(): Call[] {
  return calls.filter((call) => call.url.startsWith('api/search'))
}

describe('the Files/Code mode switch', () => {
  it('keeps the file list and asks no extra tree when switching back', async () => {
    serving(() => ok({ files: ['a.ts'], truncated: false }))
    page()
    await settle()
    expect(calls).toHaveLength(1)

    await openCode()
    expect(
      screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }),
    ).toBeTruthy()
    expect(screen.getByText(ES.codeSearchIdle)).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'a.ts' })).toBeNull()

    await fireEvent.click(screen.getByRole('button', { name: ES.modeFiles }))
    await tick()
    expect(screen.getByRole('button', { name: 'a.ts' })).toBeTruthy()
    expect(calls).toHaveLength(1)
  })
})

describe('workspace code search', () => {
  it('shows a valid snippet containing an astral character', async () => {
    const snippet = `😀${'a'.repeat(153)}needle`
    serving((url) =>
      url.startsWith('api/search')
        ? ok(searchBody({ matches: [{ path: 'emoji.txt', line: 1, column: 156, snippet }], count: 1 }))
        : ok({ files: ['emoji.txt'], truncated: false }),
    )
    page()
    await settle()
    await openCode()
    await fireEvent.input(screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }), {
      target: { value: 'needle' },
    })
    await settleSearch()
    expect(screen.getByText('L1:156')).toBeTruthy()
    expect(screen.queryByRole('alert')).toBeNull()
  })

  it('debounces typing, encodes the query and sends GET api/search', async () => {
    serving((url) =>
      url.startsWith('api/tree')
        ? ok({ files: ['a.ts'], truncated: false })
        : ok(searchBody()),
    )
    page()
    await settle()
    await openCode()
    const input = screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder })

    await fireEvent.input(input, { target: { value: 'first' } })
    await new Promise((resolve) => setTimeout(resolve, 100))
    await fireEvent.input(input, { target: { value: 'a b#ñ' } })
    await tick()
    expect(searchCalls()).toHaveLength(0)
    expect(screen.getByText(ES.codeSearching)).toBeTruthy()

    await settleSearch()
    const searches = searchCalls()
    expect(searches).toHaveLength(1)
    expect(searches[0].url).toBe(`api/search?workspace=${WS}&q=${encodeURIComponent('a b#ñ')}`)
    expect(searches[0].url).not.toContain(' ')
    expect(searches[0].url).not.toContain('#')
    expect(searches[0].init?.method ?? 'GET').toBe('GET')
  })

  it('sends nothing for a blank query and keeps the idle prompt', async () => {
    serving(() => ok({ files: ['a.ts'], truncated: false }))
    page()
    await settle()
    await openCode()
    const input = screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder })

    await fireEvent.input(input, { target: { value: '   ' } })
    await settleSearch()

    expect(searchCalls()).toHaveLength(0)
    expect(screen.getByText(ES.codeSearchIdle)).toBeTruthy()
  })

  it('draws results grouped by file with path, line:column, highlighted snippet, count and cut note', async () => {
    const body = searchBody({
      matches: [
        { path: 'src/a.ts', line: 3, column: 5, snippet: 'const Alpha = 1' },
        { path: 'src/a.ts', line: 9, column: 2, snippet: 'alpha()' },
        { path: 'docs/b.md', line: 2, column: 4, snippet: 'see alpha' },
      ],
      count: 3,
      truncated: true,
    })
    serving((url) => (url.startsWith('api/search') ? ok(body) : ok({ files: ['a.ts'], truncated: false })))
    page()
    await settle()
    await openCode()
    const input = screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder })
    await fireEvent.input(input, { target: { value: 'alpha' } })
    await settleSearch()

    expect(
      [...document.querySelectorAll('.pwa-search-group .pwa-search-path')].map(
        (node) => node.textContent,
      ),
    ).toEqual(['src/a.ts', 'docs/b.md'])
    expect(screen.getByText('L3:5')).toBeTruthy()
    expect(screen.getByText('L9:2')).toBeTruthy()
    expect(screen.getByText(ES.codeCount(3))).toBeTruthy()
    expect(screen.getByText(ES.codeTruncated(3))).toBeTruthy()
    expect(
      screen.getByRole('button', { name: ES.codeOpenResult('src/a.ts', 3) }),
    ).toBeTruthy()
    expect(
      [...document.querySelectorAll('.pwa-search-snippet mark')].map(
        (node) => node.textContent,
      ),
    ).toEqual(['Alpha', 'alpha', 'alpha'])
    expect(document.querySelector('.pwa-search-snippet')?.textContent).toContain('const')
  })

  it('says when there are no matches', async () => {
    serving((url) =>
      url.startsWith('api/search')
        ? ok(searchBody({ matches: [], count: 0, truncated: false }))
        : ok({ files: ['a.ts'], truncated: false }),
    )
    page()
    await settle()
    await openCode()
    await fireEvent.input(screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }), {
      target: { value: 'absent' },
    })
    await settleSearch()

    expect(screen.getByText(ES.codeNoResults)).toBeTruthy()
    expect(document.querySelector('.pwa-search-hit')).toBeNull()
  })

  it('shows the failure with a retry that asks the same query again', async () => {
    let tries = 0
    serving((url) => {
      if (!url.startsWith('api/search')) return ok({ files: ['a.ts'], truncated: false })
      tries += 1
      return tries === 1 ? new TypeError('Failed to fetch') : ok(searchBody())
    })
    page()
    await settle()
    await openCode()
    await fireEvent.input(screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }), {
      target: { value: 'alpha' },
    })
    await settleSearch()

    expect(screen.getByRole('alert').textContent).toBe(ES.codeFailed)
    await fireEvent.click(screen.getByRole('button', { name: ES.retry }))
    await settle()
    expect(tries).toBe(2)
    expect(searchCalls()).toHaveLength(2)
    expect(searchCalls()[1].url).toBe(searchCalls()[0].url)
    expect(screen.getByText('L3:5')).toBeTruthy()
  })

  it('words a 503 busy answer as its own sentence and retries it', async () => {
    let tries = 0
    serving((url) => {
      if (!url.startsWith('api/search')) return ok({ files: ['a.ts'], truncated: false })
      tries += 1
      return tries === 1 ? { status: 503, body: null } : ok(searchBody())
    })
    page()
    await settle()
    await openCode()
    await fireEvent.input(screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }), {
      target: { value: 'alpha' },
    })
    await settleSearch()

    expect(screen.getByRole('alert').textContent).toBe(ES.codeBusy)
    await fireEvent.click(screen.getByRole('button', { name: ES.retry }))
    await settle()
    expect(tries).toBe(2)
    expect(screen.getByText('L3:5')).toBeTruthy()
  })

  it('ignores a stale answer for an older query', async () => {
    const pending = new Map<string, (body: unknown) => void>()
    calls = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      if (url.startsWith('api/tree')) {
        return { ok: true, status: 200, json: async () => ({ files: ['a.ts'], truncated: false }) } as Response
      }
      return new Promise<Response>((resolve) => {
        pending.set(url, (body: unknown) => {
          resolve({ ok: true, status: 200, json: async () => body } as Response)
        })
      })
    })
    const resolveSearch = (url: string, body: unknown): void => {
      const done = pending.get(url)
      if (done === undefined) throw new Error(`no pending search for ${url}`)
      done(body)
    }
    page()
    await settle()
    await openCode()
    const input = screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder })

    await fireEvent.input(input, { target: { value: 'first' } })
    await settleSearch()
    await fireEvent.input(input, { target: { value: 'second' } })
    await settleSearch()
    const searches = searchCalls()
    expect(searches).toHaveLength(2)
    const first = searches[0].url
    const second = searches[1].url
    expect(first).toContain('q=first')
    expect(second).toContain('q=second')

    resolveSearch(first, searchBody({ matches: [{ path: 'old.ts', line: 1, column: 1, snippet: 'first old' }], count: 1 }))
    await settle()
    expect(screen.queryByText('L1:1')).toBeNull()
    expect(screen.getByText(ES.codeSearching)).toBeTruthy()

    resolveSearch(second, searchBody({ matches: [{ path: 'new.ts', line: 4, column: 2, snippet: 'second new' }], count: 1 }))
    await settle()
    expect(screen.getByText('L4:2')).toBeTruthy()
    expect(document.querySelector('.pwa-search-path')?.textContent).toBe('new.ts')
  })

  it('drops an in-flight answer after switching chat or workspace', async () => {
    const pending: { resolve?: (response: Response) => void } = {}
    calls = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      if (url.startsWith('api/tree')) {
        return { ok: true, status: 200, json: async () => ({ files: ['a.ts'], truncated: false }) } as Response
      }
      return new Promise<Response>((resolve) => {
        pending.resolve = resolve
      })
    })
    const first = chat('chat-one', { workspace_id: '11111111111111111111111111111111' })
    const second = chat('chat-two', { workspace_id: '22222222222222222222222222222222' })
    const view = render(Files, {
      detail: detail(first, { items: [message('m1', 'User', 'hola')] }),
      copy: ES,
      active: true,
    })
    await settle()
    await openCode()
    await fireEvent.input(screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }), {
      target: { value: 'alpha' },
    })
    await settleSearch()
    expect(searchCalls()).toHaveLength(1)

    await view.rerender({
      detail: detail(second, { items: [message('m1', 'User', 'hola')] }),
      copy: ES,
      active: true,
    })
    await settle()
    expect(screen.getByText(ES.codeSearchIdle)).toBeTruthy()
    expect(
      (screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }) as HTMLInputElement).value,
    ).toBe('')

    pending.resolve?.({
      ok: true,
      status: 200,
      json: async () =>
        searchBody({ matches: [{ path: 'old.ts', line: 1, column: 1, snippet: 'old' }], count: 1 }),
    } as Response)
    await settle()
    expect(screen.queryByText('L1:1')).toBeNull()
    expect(screen.getByText(ES.codeSearchIdle)).toBeTruthy()
  })

  it('drops an in-flight answer after switching back to Files mode', async () => {
    const pending: { resolve?: (response: Response) => void } = {}
    serving((url) => {
      if (url.startsWith('api/search')) {
        return ok(searchBody())
      }
      return ok({ files: ['a.ts'], truncated: false })
    })
    calls = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      if (url.startsWith('api/tree')) {
        return { ok: true, status: 200, json: async () => ({ files: ['a.ts'], truncated: false }) } as Response
      }
      return new Promise<Response>((resolve) => {
        pending.resolve = resolve
      })
    })
    page()
    await settle()
    await openCode()
    await fireEvent.input(screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }), {
      target: { value: 'alpha' },
    })
    await settleSearch()
    expect(searchCalls()).toHaveLength(1)

    await fireEvent.click(screen.getByRole('button', { name: ES.modeFiles }))
    await tick()
    pending.resolve?.({
      ok: true,
      status: 200,
      json: async () =>
        searchBody({ matches: [{ path: 'old.ts', line: 1, column: 1, snippet: 'old' }], count: 1 }),
    } as Response)
    await settle()

    await openCode()
    expect(screen.getByText(ES.codeSearchIdle)).toBeTruthy()
    expect(screen.queryByText('L1:1')).toBeNull()
  })

  it('opens the viewer at the result path and marks the matched line', async () => {
    serving((url) => {
      if (url.startsWith('api/tree')) return ok({ files: ['src/a.ts'], truncated: false })
      if (url.startsWith('api/search')) {
        return ok(
          searchBody({
            matches: [{ path: 'src/a.ts', line: 2, column: 3, snippet: 'matched line' }],
            count: 1,
          }),
        )
      }
      return ok(
        file({
          path: 'src/a.ts',
          content: 'one\nmatched line\nthree',
          size: 25,
        }),
      )
    })
    page()
    await settle()
    await openCode()
    await fireEvent.input(screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }), {
      target: { value: 'matched' },
    })
    await settleSearch()

    await fireEvent.click(screen.getByRole('button', { name: ES.codeOpenResult('src/a.ts', 2) }))
    await settle()

    expect(calls.at(-1)?.url).toBe(`api/file?workspace=${WS}&path=src%2Fa.ts`)
    expect(screen.getByRole('heading', { name: 'src/a.ts' })).toBeTruthy()
    const hit = document.querySelector('.pwa-code-row-hit')
    expect(hit).toBeTruthy()
    expect(hit?.textContent).toContain('matched line')
    expect(document.querySelectorAll('.pwa-code-row-hit')).toHaveLength(1)

    await fireEvent.click(screen.getByRole('button', { name: ES.backToFiles }))
    await settle()
    expect(
      screen.getByRole('searchbox', { name: ES.codeSearchPlaceholder }),
    ).toBeTruthy()
  })
})

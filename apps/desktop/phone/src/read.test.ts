// The phone's two one-shot reads (phone-sessions S1, S2, T3): the saved list and
// one stored session's transcript. They are GETs answered in one piece - the
// streams of S4 are `live.ts`'s - so this module owns exactly three decisions: the
// URL is relative, every failure is a typed value, and a body this side cannot
// read is never treated as data.
//
// The fake stands in for the browser's `fetch`: it records the request and answers
// what the case needs, so every assertion here is about THIS module's decision.

import { afterEach, describe, expect, it, vi } from 'vitest'
import { savedThread, savedView, savedRow } from '../../src/test-support/phone'
import {
  asSearch,
  get,
  parseSettingsDocument,
  savedThreadOf,
  savedViewOf,
  searchViewOf,
  settingsDocumentOf,
  settingsViewOf,
} from './read'

/** One call the fake was handed. */
interface Call {
  url: string
  init: RequestInit | undefined
}

let calls: Call[] = []

/** Answers every request with `status` and `body`, recording what it was asked. */
function answering(status: number, body: string): void {
  calls = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, init })
    return {
      ok: status >= 200 && status < 300,
      status,
      json: async () => JSON.parse(body),
    } as Response
  })
}

/** Fails the request the way a phone that walked out of its tailnet does. */
function unreachable(): void {
  calls = []
  vi.stubGlobal('fetch', async () => {
    throw new TypeError('Failed to fetch')
  })
}

afterEach(() => vi.unstubAllGlobals())

describe('one read of one route', () => {
  it('reads the relative URL it is given, as a GET, with no credential of its own', async () => {
    answering(200, '{"total":0}')

    const answer = await get('api/saved')

    expect(answer).toEqual({ ok: true, data: { total: 0 } })
    expect(calls).toHaveLength(1)
    expect(calls[0].url).toBe('api/saved')
    expect(calls[0].url.startsWith('/')).toBe(false)
    expect(calls[0].init?.method ?? 'GET').toBe('GET')
    // The browser adds the same-site evidence; this side writes no auth header.
    expect(calls[0].init?.headers ?? {}).not.toHaveProperty('Authorization')
  })

  it('reads a 404 as the session that left the index, and never as data', async () => {
    answering(404, 'not found')

    expect(await get('api/session?id=abc')).toEqual({ ok: false, failure: 'missing' })
  })

  it('reads a refusal and a dropped connection as their own failures', async () => {
    answering(503, 'the computer is not ready for the phone yet')
    expect(await get('api/session?id=abc')).toEqual({
      ok: false,
      failure: 'refused',
      status: 503,
    })

    answering(500, 'boom')
    expect(await get('api/saved')).toEqual({ ok: false, failure: 'refused', status: 500 })

    unreachable()
    expect(await get('api/saved')).toEqual({ ok: false, failure: 'network' })
  })

  it('never calls a body it could not read data', async () => {
    answering(200, 'not json')
    expect(await get('api/saved')).toEqual({ ok: false, failure: 'refused' })

    answering(200, '"a string"')
    expect(await get('api/saved')).toEqual({ ok: false, failure: 'refused' })
  })
})

describe('what a snapshot has to be', () => {
  it('accepts the saved list the server really answers', () => {
    const view = savedView([savedRow('a')])

    expect(savedViewOf(view)).toEqual(view)
  })

  it('refuses a body without the rows and the real total', () => {
    // A page that drew a snapshot it could not read would say "no session is
    // saved" about a computer that has many.
    expect(savedViewOf({ total: 3 })).toBeNull()
    expect(savedViewOf({ rows: [], total: '3' })).toBeNull()
    expect(savedViewOf(null)).toBeNull()
    expect(savedViewOf([])).toBeNull()
  })

  it('accepts a transcript only with its row, its state and its rows', () => {
    const thread = savedThread(savedRow('a'))

    expect(savedThreadOf(thread)).toEqual(thread)
    expect(savedThreadOf({ chat: savedRow('a') })).toBeNull()
    expect(savedThreadOf({ chat: savedRow('a'), state: 'Elsewhere', items: [] })).toBeNull()
    expect(savedThreadOf(null)).toBeNull()
  })

  it('keeps the two states the server words, and no third', () => {
    for (const state of ['Ready', 'Unreadable'] as const) {
      const thread = savedThread(savedRow('a'), { state })
      expect(savedThreadOf(thread)?.state).toBe(state)
    }
    // pwa-parity S4: the transcript is read backwards in pages, so no file is
    // "too long" any more and the retired state is not accepted.
    expect(savedThreadOf(savedThread(savedRow('a'), { state: 'TooLong' as never }))).toBeNull()
  })
})

describe('the workspace code search shape (pwa-parity S10, T11)', () => {
  const MATCH = { path: 'src/a.ts', line: 3, column: 5, snippet: 'const alpha = 1' }
  const SEARCH = { matches: [MATCH], count: 1, truncated: false }

  it('bounds a snippet in code points, not UTF-16 units', () => {
    const snippet = `😀${'a'.repeat(153)}needle` // 160 chars, 161 UTF-16 units
    const view = {
      matches: [{ path: 'a.txt', line: 1, column: 1, snippet }],
      count: 1,
      truncated: false,
    }
    expect(searchViewOf(view)).toEqual(view)
  })

  it('accepts the server answer and refuses anything else', () => {
    expect(searchViewOf(SEARCH)).toEqual(SEARCH)
    expect(searchViewOf({ matches: [], count: 0, truncated: true })).toEqual({
      matches: [],
      count: 0,
      truncated: true,
    })
    for (const bad of [
      null,
      [],
      { ...SEARCH, matches: 'nope' },
      { ...SEARCH, matches: [null] },
      { ...SEARCH, matches: [{ ...MATCH, path: '' }] },
      { ...SEARCH, matches: [{ ...MATCH, path: 'a'.repeat(1025) }] },
      { ...SEARCH, matches: [{ ...MATCH, path: 3 }] },
      { ...SEARCH, matches: [{ ...MATCH, line: 0 }] },
      { ...SEARCH, matches: [{ ...MATCH, line: 1.5 }] },
      { ...SEARCH, matches: [{ ...MATCH, line: '3' }] },
      { ...SEARCH, matches: [{ ...MATCH, column: 0 }] },
      { ...SEARCH, matches: [{ ...MATCH, column: 2.5 }] },
      { ...SEARCH, matches: [{ ...MATCH, snippet: 7 }] },
      { ...SEARCH, matches: [{ ...MATCH, snippet: 'a'.repeat(161) }] },
      { ...SEARCH, count: '1' },
      { ...SEARCH, count: -1 },
      { ...SEARCH, truncated: 'false' },
      { matches: [], count: 0 },
    ]) {
      expect(searchViewOf(bad), JSON.stringify(bad)).toBeNull()
    }
  })

  it('keeps a failed read and turns a bad shape into a refusal', () => {
    const failed = { ok: false as const, failure: 'network' as const }
    expect(asSearch(failed)).toEqual(failed)
    expect(asSearch({ ok: true, data: { matches: 'nope' } })).toEqual({
      ok: false,
      failure: 'refused',
    })
    expect(asSearch({ ok: true, data: SEARCH })).toEqual({ ok: true, data: SEARCH })
  })
})

describe('the safe settings view shape (pwa-parity S11, T13b)', () => {
  const VIEW = {
    theme: 'dark',
    font: 'system',
    font_size: '100',
    language: 'es',
    notifications: 'when-unfocused',
    terminal: {
      shell: 'auto',
      font_size: 13,
      scrollback: 1000,
      cursor_blink: true,
      cursor_style: 'block',
      right_click: 'smart',
    },
    editor: {
      markdown_view: 'preview',
      font_size: 13,
      tab_size: 2,
      word_wrap: false,
      highlight_limit_kb: 200,
    },
    account: [{ name: 'anthropic', status: 'Ready', reason: null }],
    phone_push: {
      enabled: true,
      devices: [
        {
          label: 'Android · Chrome',
          created_at: 1765000000000,
          last_push_at: null,
          last_result: { outcome: 'ok', status: null, network: null, at_ms: 1765000001000 },
        },
      ],
    },
  }

  it('accepts the server answer with every closed enum and push device', () => {
    expect(settingsViewOf(VIEW)).toEqual(VIEW)
    expect(settingsViewOf({ ...VIEW, language: null })).toEqual({ ...VIEW, language: null })
    expect(settingsViewOf({ ...VIEW, phone_push: { enabled: false, devices: [] } })).not.toBeNull()
  })

  it('refuses wrong shapes, unknown enums and out-of-range preferences', () => {
    const bads: unknown[] = [
      null,
      [],
      { ...VIEW, theme: 'neon' },
      { ...VIEW, font: 'comic-sans' },
      { ...VIEW, font_size: '150' },
      { ...VIEW, language: 'fr' },
      { ...VIEW, language: undefined },
      { ...VIEW, notifications: 'always' },
      { ...VIEW, terminal: { ...VIEW.terminal, font_size: 9 } },
      { ...VIEW, terminal: { ...VIEW.terminal, scrollback: 50 } },
      { ...VIEW, terminal: { ...VIEW.terminal, shell: 'bash' } },
      { ...VIEW, terminal: { ...VIEW.terminal, cursor_blink: 'yes' } },
      { ...VIEW, editor: { ...VIEW.editor, tab_size: 3 } },
      { ...VIEW, editor: { ...VIEW.editor, highlight_limit_kb: 4096 } },
      { ...VIEW, editor: { ...VIEW.editor, markdown_view: 'html' } },
      { ...VIEW, account: [{ name: 'anthropic', status: 'Broken', reason: null }] },
      { ...VIEW, account: [{ name: '', status: 'Ready', reason: null }] },
      { ...VIEW, phone_push: { enabled: 'yes', devices: [] } },
      { ...VIEW, phone_push: { enabled: true, devices: [{ label: 'x', created_at: 'now' }] } },
      {
        ...VIEW,
        phone_push: {
          enabled: true,
          devices: [{ label: 'x', created_at: 1, last_result: { outcome: 'lost', at_ms: 1 } }],
        },
      },
      {
        ...VIEW,
        phone_push: {
          enabled: true,
          devices: [{ label: 'x', created_at: 1, last_result: { outcome: 'network', at_ms: 1, network: 'dns' } }],
        },
      },
    ]
    for (const bad of bads) expect(settingsViewOf(bad), JSON.stringify(bad)).toBeNull()
  })

  it('accepts only a JSON object inside the size bound as a settings document', () => {
    const doc = { kind: 'gentle-desk-settings', schema: 1 }
    expect(settingsDocumentOf(doc)).toEqual(doc)
    expect(settingsDocumentOf(JSON.parse('{"kind":"gentle-desk-settings"}'))).toEqual({
      kind: 'gentle-desk-settings',
    })
    expect(settingsDocumentOf([])).toBeNull()
    expect(settingsDocumentOf('a string')).toBeNull()
    expect(settingsDocumentOf({ pad: 'x'.repeat(16 * 1024) })).toBeNull()
    expect(parseSettingsDocument(JSON.stringify(doc))).toEqual(doc)
    expect(parseSettingsDocument('not json')).toBeNull()
    expect(parseSettingsDocument('[]')).toBeNull()
    expect(parseSettingsDocument('x'.repeat(16 * 1024 + 1))).toBeNull()
  })
})

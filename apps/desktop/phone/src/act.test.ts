// The phone's three actions against a fake fetch (phone-access S6 P2, T4): the
// exact request each one makes, and the typed answer it folds - one test per rule.
//
// The fake stands in for the browser's `fetch` and does nothing else: it records
// what it was given and answers what the case needs, so every assertion here is
// about THIS module's decision and never about a server.

import { afterEach, describe, expect, it, vi } from 'vitest'
import { confirmedAnswer, valueAnswer, CANCELLED } from '../../src/dialogs/answer'
import { perform, type ActRequest } from './act'

/** One call the fake was handed. */
interface Call {
  url: string
  init: RequestInit
}

let calls: Call[] = []

/** Answers every request with `status` and `body`, recording what it was asked. */
function answering(status: number, body: string): void {
  calls = []
  vi.stubGlobal('fetch', async (url: string, init: RequestInit) => {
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

const SEND: ActRequest = { kind: 'send', chat: 'chat-one', text: 'hola' }

describe("the phone's actions on the wire", () => {
  it('posts a prompt to the send route, relative, as JSON, with nothing else', async () => {
    answering(200, '{"ok":true,"queued":false}')

    const outcome = await perform(SEND)

    expect(outcome).toEqual({ ok: true, queued: false, stopped: false })
    expect(calls).toHaveLength(1)
    expect(calls[0].url).toBe('api/send')
    expect(calls[0].init.method).toBe('POST')
    // The one header this side writes: the body's own type. The browser adds the
    // same-site evidence, and the phone has no credential of its own to add.
    expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(calls[0].init.body).toBe('{"chat":"chat-one","text":"hola"}')
  })

  it('posts a stop with the chat alone, and reads what it stopped', async () => {
    answering(200, '{"ok":true,"stopped":true}')

    const outcome = await perform({ kind: 'stop', chat: 'chat-one' })

    expect(outcome).toEqual({ ok: true, queued: false, stopped: true })
    expect(calls[0].url).toBe('api/stop')
    expect(calls[0].init.body).toBe('{"chat":"chat-one"}')
  })

  it('posts an answer with the dialog snapshot named, in the desktop answer shape', async () => {
    answering(200, '{"ok":true}')

    const outcome = await perform({
      kind: 'answer',
      chat: 'chat-one',
      dialog: 'dlg-7',
      answer: confirmedAnswer(true),
    })

    expect(outcome).toEqual({ ok: true, queued: false, stopped: false })
    expect(calls[0].url).toBe('api/answer')
    expect(calls[0].init.body).toBe(
      '{"chat":"chat-one","dialog":"dlg-7","answer":{"type":"Confirmed","data":{"confirmed":true}}}',
    )
  })

  it('carries a typed answer and a cancelled one as the desktop writes them', async () => {
    answering(200, '{"ok":true}')
    await perform({ kind: 'answer', chat: 'c', dialog: 'd', answer: valueAnswer('mi-perfil') })
    expect(calls[0].init.body).toBe(
      '{"chat":"c","dialog":"d","answer":{"type":"Value","data":{"value":"mi-perfil"}}}',
    )

    answering(200, '{"ok":true}')
    await perform({ kind: 'answer', chat: 'c', dialog: 'd', answer: CANCELLED })
    expect(calls[0].init.body).toBe('{"chat":"c","dialog":"d","answer":{"type":"Cancelled"}}')
  })

  it('says the prompt is queued when the app queued it for a working slot', async () => {
    answering(200, '{"ok":true,"queued":true}')

    expect(await perform(SEND)).toEqual({ ok: true, queued: true, stopped: false })
  })
})

describe('a refusal is a typed value, never a thrown error', () => {
  it.each([
    [403, 'forbidden'],
    [404, 'gone'],
    [413, 'tooLong'],
    [429, 'tooMany'],
    [503, 'unavailable'],
    [400, 'refused'],
    [405, 'refused'],
    [415, 'refused'],
  ])('answers a %i as `%s` and keeps the status', async (status, failure) => {
    answering(status, 'a body the phone never shows')

    expect(await perform(SEND)).toEqual({ ok: false, failure, status })
  })

  it('reads a 409 on a prompt as a busy chat and on an answer as a stale question', async () => {
    answering(409, 'this chat cannot take a prompt right now')
    expect(await perform(SEND)).toEqual({ ok: false, failure: 'busy', status: 409 })

    answering(409, 'that question is no longer waiting')
    expect(await perform({ kind: 'answer', chat: 'c', dialog: 'd', answer: CANCELLED })).toEqual({
      ok: false,
      failure: 'stale',
      status: 409,
    })
  })

  it('reads a dropped connection as its own failure, with no status', async () => {
    unreachable()

    expect(await perform(SEND)).toEqual({ ok: false, failure: 'network', status: null })
  })

  it('never calls an answer it could not read a success', async () => {
    answering(200, 'not json')

    expect(await perform(SEND)).toEqual({ ok: false, failure: 'refused', status: 200 })
  })

  it('never calls an object without `ok: true` a success', async () => {
    answering(200, '{"queued":true}')

    expect(await perform(SEND)).toEqual({ ok: false, failure: 'refused', status: 200 })
  })
})

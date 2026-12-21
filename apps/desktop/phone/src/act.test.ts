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

  it('reads a 423 on a prompt as the agent still working, with its own sentence', async () => {
    answering(423, 'the agent is working; try again when the turn ends')

    expect(await perform(SEND)).toEqual({ ok: false, failure: 'working', status: 423 })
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

// `continue` (phone-sessions S4, T3): one POST naming the opaque id of a saved row,
// and an answer that carries the chat it opened - which is what write-to-resume
// sends to next.
describe('continue', () => {
  it('posts the opaque id, and reads the chat and which of the two it was', async () => {
    answering(200, '{"chat":"session:C:\\\\sessions\\\\a.jsonl","state":"opened"}')

    const outcome = await perform({ kind: 'continue', session: 'a1b2c3' })

    expect(outcome).toEqual({
      ok: true,
      queued: false,
      stopped: false,
      chat: 'session:C:\\sessions\\a.jsonl',
      state: 'opened',
    })
    expect(calls[0].url).toBe('api/continue')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.body).toBe('{"id":"a1b2c3"}')
  })

  it('reads already-open as its own state, so the screen can say it once', async () => {
    answering(200, '{"chat":"session:a","state":"already_open"}')

    expect(await perform({ kind: 'continue', session: 'a1b2c3' })).toMatchObject({
      ok: true,
      state: 'already_open',
    })
  })

  it('reads the live cap as its own failure: a 409 here is not a busy chat', async () => {
    // The server answers 409 for the cap alone on this route (S5, L9), so the
    // sentence the screen draws is the cap's - never the chat's.
    answering(409, 'your computer has no room for another chat right now')

    expect(await perform({ kind: 'continue', session: 'a1b2c3' })).toEqual({
      ok: false,
      failure: 'cap',
      status: 409,
    })
  })

  it('reads a 404 as the session that is no longer on the computer', async () => {
    answering(404, 'not found')

    expect(await perform({ kind: 'continue', session: 'a1b2c3' })).toEqual({
      ok: false,
      failure: 'noSession',
      status: 404,
    })
  })

  it('keeps the budget and the busy computer as the failures they are', async () => {
    answering(429, 'too many actions')
    expect(await perform({ kind: 'continue', session: 'a' })).toEqual({
      ok: false,
      failure: 'tooMany',
      status: 429,
    })

    answering(503, 'the app has not finished starting')
    expect(await perform({ kind: 'continue', session: 'a' })).toEqual({
      ok: false,
      failure: 'unavailable',
      status: 503,
    })
  })

  it('never calls a 200 with nothing opened a success', async () => {
    // A 200 whose body names no chat leaves write-to-resume nowhere to send.
    answering(200, '{"ok":true}')
    expect(await perform({ kind: 'continue', session: 'a' })).toEqual({
      ok: false,
      failure: 'refused',
      status: 200,
    })

    answering(200, '{"chat":"session:a","state":"elsewhere"}')
    expect(await perform({ kind: 'continue', session: 'a' })).toEqual({
      ok: false,
      failure: 'refused',
      status: 200,
    })
  })
})

// new-chat and close-chat (phone-new-chat S1, S5, T3): the two new actions in the
// same closed allowlist, with their own failure meanings.
describe('new chat', () => {
  it('posts the opaque workspace id and the first message, and reads the chat it opened', async () => {
    answering(200, '{"chat":"new-1","state":"opened"}')

    const outcome = await perform({ kind: 'new', workspace: 'id-a', text: 'hola' })

    expect(outcome).toEqual({
      ok: true,
      queued: false,
      stopped: false,
      chat: 'new-1',
      state: 'opened',
    })
    expect(calls[0].url).toBe('api/new')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(calls[0].init.body).toBe('{"workspace":"id-a","text":"hola"}')
  })

  it('carries the validated attachments on the new-chat body, and omits the field when empty', async () => {
    answering(200, '{"chat":"new-1","state":"opened"}')

    await perform({
      kind: 'new',
      workspace: 'id-a',
      text: 'hola',
      attachments: [
        { kind: 'image', name: 'foto.jpg', data: 'aGk=' },
        { kind: 'document', name: 'nota.pdf', data: 'JVBERg==' },
      ],
    })

    expect(calls[0].url).toBe('api/new')
    expect(JSON.parse(calls[0].init.body as string)).toEqual({
      workspace: 'id-a',
      text: 'hola',
      attachments: [
        { kind: 'image', name: 'foto.jpg', data: 'aGk=' },
        { kind: 'document', name: 'nota.pdf', data: 'JVBERg==' },
      ],
    })

    answering(200, '{"chat":"new-1","state":"opened"}')
    await perform({ kind: 'new', workspace: 'id-a', text: 'hola', attachments: [] })
    expect(calls[0].init.body).toBe('{"workspace":"id-a","text":"hola"}')
  })

  it('reads the live cap as cap and an unknown workspace as its own 404 failure', async () => {
    answering(409, 'your computer has no room for another chat right now')
    expect(await perform({ kind: 'new', workspace: 'id-a', text: 'hola' })).toEqual({
      ok: false,
      failure: 'cap',
      status: 409,
    })

    answering(404, 'not found')
    expect(await perform({ kind: 'new', workspace: 'id-a', text: 'hola' })).toEqual({
      ok: false,
      failure: 'noWorkspace',
      status: 404,
    })
  })

  it('keeps network, unavailable and too many as their own failures', async () => {
    unreachable()
    expect(await perform({ kind: 'new', workspace: 'id-a', text: 'hola' })).toEqual({
      ok: false,
      failure: 'network',
      status: null,
    })

    answering(503, 'the app has not finished starting')
    expect(await perform({ kind: 'new', workspace: 'id-a', text: 'hola' })).toEqual({
      ok: false,
      failure: 'unavailable',
      status: 503,
    })

    answering(429, 'too many actions')
    expect(await perform({ kind: 'new', workspace: 'id-a', text: 'hola' })).toEqual({
      ok: false,
      failure: 'tooMany',
      status: 429,
    })
  })

  it('never calls a 200 without a chat opened a success', async () => {
    answering(200, '{"ok":true}')
    expect(await perform({ kind: 'new', workspace: 'id-a', text: 'hola' })).toEqual({
      ok: false,
      failure: 'refused',
      status: 200,
    })

    answering(200, '{"chat":"new-1","state":"already_open"}')
    expect(await perform({ kind: 'new', workspace: 'id-a', text: 'hola' })).toEqual({
      ok: false,
      failure: 'refused',
      status: 200,
    })
  })
})

describe('close chat', () => {
  it('posts the chat and force, and reads the closed answer', async () => {
    answering(200, '{"chat":"chat-one","state":"closed"}')

    const outcome = await perform({ kind: 'close', chat: 'chat-one', force: true })

    expect(outcome).toEqual({
      ok: true,
      queued: false,
      stopped: false,
      chat: 'chat-one',
      state: 'closed',
    })
    expect(calls[0].url).toBe('api/close')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.body).toBe('{"chat":"chat-one","force":true}')
  })

  it('sends force false for an idle close', async () => {
    answering(200, '{"chat":"chat-one","state":"closed"}')

    await perform({ kind: 'close', chat: 'chat-one', force: false })

    expect(calls[0].init.body).toBe('{"chat":"chat-one","force":false}')
  })

  it('reads a 409 as busy, a 404 as gone, and a bad 200 as a refusal', async () => {
    answering(409, 'this chat cannot take a prompt right now')
    expect(await perform({ kind: 'close', chat: 'chat-one', force: false })).toEqual({
      ok: false,
      failure: 'busy',
      status: 409,
    })

    answering(404, 'not found')
    expect(await perform({ kind: 'close', chat: 'chat-one', force: false })).toEqual({
      ok: false,
      failure: 'gone',
      status: 404,
    })

    answering(200, '{"chat":"chat-one"}')
    expect(await perform({ kind: 'close', chat: 'chat-one', force: false })).toEqual({
      ok: false,
      failure: 'refused',
      status: 200,
    })
  })
})

describe("the phone's stop of one agent (pwa-parity S1)", () => {
  it('posts the chat and the agent to the agent/stop route', async () => {
    answering(200, '{"ok":true,"stopped":true}')

    const outcome = await perform({ kind: 'agentStop', chat: 'chat-one', agent: 'h1' })

    expect(outcome).toEqual({ ok: true, queued: false, stopped: true })
    expect(calls[0].url).toBe('api/agent/stop')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(calls[0].init.body).toBe('{"chat":"chat-one","agent":"h1"}')
  })

  it('reads stopped:false as a no-op and a 404 as the chat being gone', async () => {
    answering(200, '{"ok":true,"stopped":false}')
    expect(await perform({ kind: 'agentStop', chat: 'chat-one', agent: 'h1' })).toEqual({
      ok: true,
      queued: false,
      stopped: false,
    })

    answering(404, 'not found')
    expect(await perform({ kind: 'agentStop', chat: 'chat-one', agent: 'h1' })).toEqual({
      ok: false,
      failure: 'gone',
      status: 404,
    })
  })
})

describe('T1 probe: agentStop refusals (pwa-parity S1)', () => {
  it('maps each refusal status and keeps the exact POST body', async () => {
    for (const [status, failure] of [
      [400, 'refused'],
      [405, 'refused'],
      [415, 'refused'],
      [429, 'tooMany'],
      [503, 'unavailable'],
    ] as const) {
      answering(status, 'nope')
      expect(await perform({ kind: 'agentStop', chat: 'c', agent: 'a' })).toEqual({
        ok: false,
        failure,
        status,
      })
      expect(calls[0].url).toBe('api/agent/stop')
      expect(calls[0].init.method).toBe('POST')
      expect(calls[0].init.body).toBe('{"chat":"c","agent":"a"}')
    }
    unreachable()
    expect(await perform({ kind: 'agentStop', chat: 'c', agent: 'a' })).toEqual({
      ok: false,
      failure: 'network',
      status: null,
    })
  })
})

describe('rename and delete a chat (pwa-parity S2)', () => {
  it('posts the chat and the name to chat/rename and the chat alone to chat/delete', async () => {
    answering(200, '{"ok":true}')

    expect(await perform({ kind: 'chatRename', chat: 'chat-one', name: 'Carta nueva' })).toEqual({
      ok: true,
      queued: false,
      stopped: false,
    })
    expect(calls[0].url).toBe('api/chat/rename')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.body).toBe('{"chat":"chat-one","name":"Carta nueva"}')

    answering(200, '{"ok":true}')
    expect(await perform({ kind: 'chatDelete', chat: 'chat-one' })).toEqual({
      ok: true,
      queued: false,
      stopped: false,
    })
    expect(calls[0].url).toBe('api/chat/delete')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.body).toBe('{"chat":"chat-one"}')
  })

  it('reads a 409 as the chat having no session file yet and a 423 as working', async () => {
    answering(409, 'this chat has no session file yet')
    expect(await perform({ kind: 'chatRename', chat: 'chat-one', name: 'x' })).toEqual({
      ok: false,
      failure: 'noSessionYet',
      status: 409,
    })
    expect(await perform({ kind: 'chatDelete', chat: 'chat-one' })).toEqual({
      ok: false,
      failure: 'noSessionYet',
      status: 409,
    })

    answering(423, 'the agent is working; try again when the turn ends')
    expect(await perform({ kind: 'chatDelete', chat: 'chat-one' })).toEqual({
      ok: false,
      failure: 'working',
      status: 423,
    })
  })
})

describe('creating a workspace (pwa-parity S5)', () => {
  it('posts the parent and name to workspace/create, or the name alone for home', async () => {
    answering(200, '{"ok":true,"id":"a1b2c3","label":"Nueva"}')

    const outcome = await perform({ kind: 'workspaceCreate', workspace: 'p1', name: 'Nueva' })

    expect(outcome).toEqual({
      ok: true,
      queued: false,
      stopped: false,
      workspace: { id: 'a1b2c3', label: 'Nueva' },
    })
    expect(calls[0].url).toBe('api/workspace/create')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.body).toBe('{"workspace":"p1","name":"Nueva"}')

    answering(200, '{"ok":true,"id":"a1b2c3","label":"Casa"}')
    await perform({ kind: 'workspaceCreate', workspace: null, name: 'Casa' })
    expect(calls[0].url).toBe('api/workspace/create')
    expect(calls[0].init.body).toBe('{"name":"Casa"}')
  })

  it('maps the refusals: 400 name, 409 exists, 404 gone folder, 500 failed, bad 200 refused', async () => {
    for (const [status, failure] of [
      [400, 'workspaceName'],
      [409, 'workspaceExists'],
      [404, 'noWorkspace'],
      [500, 'workspaceFailed'],
    ] as const) {
      answering(status, 'nope')
      expect(await perform({ kind: 'workspaceCreate', workspace: null, name: 'x' })).toEqual({
        ok: false,
        failure,
        status,
      })
    }
    answering(200, '{"ok":true,"id":"","label":"x"}')
    expect(await perform({ kind: 'workspaceCreate', workspace: null, name: 'x' })).toEqual({
      ok: false,
      failure: 'refused',
      status: 200,
    })
  })
})

describe('adopting an existing folder (pwa-parity S10)', () => {
  it('posts the base workspace and relative path to workspace/adopt, or only what was named', async () => {
    answering(200, '{"ok":true,"id":"a1b2c3","label":"Docs"}')

    const outcome = await perform({
      kind: 'workspaceAdopt',
      workspace: 'p1',
      path: 'docs/sub',
    })

    expect(outcome).toEqual({
      ok: true,
      queued: false,
      stopped: false,
      workspace: { id: 'a1b2c3', label: 'Docs' },
    })
    expect(calls[0].url).toBe('api/workspace/adopt')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(calls[0].init.body).toBe('{"workspace":"p1","path":"docs/sub"}')

    answering(200, '{"ok":true,"id":"b2c3d4","label":"Home"}')
    await perform({ kind: 'workspaceAdopt', workspace: null, path: '' })
    expect(calls[0].url).toBe('api/workspace/adopt')
    expect(calls[0].init.body).toBe('{}')

    answering(200, '{"ok":true,"id":"c3d4e5","label":"Inside"}')
    await perform({ kind: 'workspaceAdopt', workspace: 'p1' })
    expect(calls[0].init.body).toBe('{"workspace":"p1"}')

    answering(200, '{"ok":true,"id":"d4e5f6","label":"Home"}')
    await perform({ kind: 'workspaceAdopt', path: 'docs' })
    expect(calls[0].init.body).toBe('{"path":"docs"}')
  })

  it('accepts a 200 only with ok:true and non-empty id and label', async () => {
    for (const body of [
      '{"id":"a1b2c3","label":"Docs"}',
      '{"ok":false,"id":"a1b2c3","label":"Docs"}',
      '{"ok":"true","id":"a1b2c3","label":"Docs"}',
      '{"ok":true,"id":"","label":"Docs"}',
      '{"ok":true,"id":"a1b2c3","label":""}',
      'not json',
    ]) {
      answering(200, body)
      expect(await perform({ kind: 'workspaceAdopt', workspace: 'p1' })).toEqual({
        ok: false,
        failure: 'refused',
        status: 200,
      })
    }
  })

  it('maps the refusals like workspace/create, plus a dropped connection', async () => {
    for (const [status, failure] of [
      [400, 'refused'],
      [403, 'forbidden'],
      [404, 'noWorkspace'],
      [409, 'workspaceExists'],
      [429, 'tooMany'],
      [500, 'workspaceFailed'],
      [503, 'unavailable'],
    ] as const) {
      answering(status, 'nope')
      expect(await perform({ kind: 'workspaceAdopt', workspace: null })).toEqual({
        ok: false,
        failure,
        status,
      })
    }
    unreachable()
    expect(await perform({ kind: 'workspaceAdopt' })).toEqual({
      ok: false,
      failure: 'network',
      status: null,
    })
  })
})

describe('model and effort (pwa-parity S6)', () => {
  it('sends model and effort on new only when given', async () => {
    answering(200, '{"chat":"new-1","state":"opened"}')
    await perform({ kind: 'new', workspace: 'w', text: 'hola' })
    expect(calls[0].init.body).toBe('{"workspace":"w","text":"hola"}')

    answering(200, '{"chat":"new-1","state":"opened"}')
    await perform({
      kind: 'new',
      workspace: 'w',
      text: 'hola',
      model: { provider: 'prov', model_id: 'm1' },
      effort: 'high',
    })
    expect(calls[0].init.body).toBe(
      '{"workspace":"w","text":"hola","model":{"provider":"prov","model_id":"m1"},"effort":"high"}',
    )
  })

  it('posts the three chat composer actions to their routes', async () => {
    answering(200, '{"ok":true}')
    expect(await perform({ kind: 'chatComposer', chat: 'c' })).toEqual({
      ok: true,
      queued: false,
      stopped: false,
    })
    expect(calls[0].url).toBe('api/chat/composer')
    expect(calls[0].init.body).toBe('{"chat":"c"}')

    answering(200, '{"ok":true}')
    await perform({ kind: 'chatModel', chat: 'c', provider: 'prov', model_id: 'm1' })
    expect(calls[0].url).toBe('api/chat/model')
    expect(calls[0].init.body).toBe('{"chat":"c","provider":"prov","model_id":"m1"}')

    answering(200, '{"ok":true}')
    await perform({ kind: 'chatEffort', chat: 'c', level: 'high' })
    expect(calls[0].url).toBe('api/chat/effort')
    expect(calls[0].init.body).toBe('{"chat":"c","level":"high"}')
  })
})

describe('queued prompts (pwa-parity S7)', () => {
  it('posts take and drop with the chat and the prompt id, and reads the taken text', async () => {
    answering(200, '{"ok":true,"text":"primero"}')

    expect(await perform({ kind: 'queueTake', chat: 'c', id: 7 })).toEqual({
      ok: true,
      queued: false,
      stopped: false,
      text: 'primero',
    })
    expect(calls[0].url).toBe('api/queue/take')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.body).toBe('{"chat":"c","id":7}')

    answering(200, '{"ok":true}')
    expect(await perform({ kind: 'queueDrop', chat: 'c', id: 7 })).toEqual({
      ok: true,
      queued: false,
      stopped: false,
    })
    expect(calls[0].url).toBe('api/queue/drop')
    expect(calls[0].init.body).toBe('{"chat":"c","id":7}')
  })

  it('refuses a take answer without its text, and a 404 is the prompt being gone', async () => {
    answering(200, '{"ok":true}')
    expect(await perform({ kind: 'queueTake', chat: 'c', id: 7 })).toEqual({
      ok: false,
      failure: 'refused',
      status: 200,
    })

    answering(200, '{"ok":false,"text":"x"}')
    expect(await perform({ kind: 'queueTake', chat: 'c', id: 7 })).toEqual({
      ok: false,
      failure: 'refused',
      status: 200,
    })

    answering(404, 'not found')
    expect(await perform({ kind: 'queueDrop', chat: 'c', id: 7 })).toEqual({
      ok: false,
      failure: 'gone',
      status: 404,
    })
  })
})

describe('the review-mode switch (pwa-parity S9)', () => {
  it('posts the chat, enabled and scope to review/mode, and reads ok:true', async () => {
    answering(200, '{"ok":true}')

    const outcome = await perform({ kind: 'reviewMode', chat: 'chat-one', enabled: false, scope: 'global' })

    expect(outcome).toEqual({ ok: true, queued: false, stopped: false })
    expect(calls[0].url).toBe('api/review/mode')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(calls[0].init.body).toBe('{"chat":"chat-one","enabled":false,"scope":"global"}')

    answering(200, '{"ok":true}')
    await perform({ kind: 'reviewMode', chat: 'c', enabled: true, scope: 'clone' })
    expect(calls[0].init.body).toBe('{"chat":"c","enabled":true,"scope":"clone"}')
  })

  it('posts the chat alone to review/confirm, with no token on this side', async () => {
    answering(200, '{"ok":true}')

    expect(await perform({ kind: 'reviewConfirm', chat: 'chat-one' })).toEqual({
      ok: true,
      queued: false,
      stopped: false,
    })
    expect(calls[0].url).toBe('api/review/confirm')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.body).toBe('{"chat":"chat-one"}')
    expect(calls[0].init.body).not.toContain('token')
  })

  it('accepts a 200 only with ok:true, refusing every other body', async () => {
    for (const body of ['{"ok":false}', '{}', '{"ok":"true"}', 'not json']) {
      answering(200, body)
      expect(await perform({ kind: 'reviewMode', chat: 'c', enabled: true, scope: 'clone' })).toEqual({
        ok: false,
        failure: 'refused',
        status: 200,
      })
      answering(200, body)
      expect(await perform({ kind: 'reviewConfirm', chat: 'c' })).toEqual({
        ok: false,
        failure: 'refused',
        status: 200,
      })
    }
  })

  it('maps the review routes refusals and a dropped connection', async () => {
    for (const [status, failure] of [
      [400, 'refused'],
      [404, 'gone'],
      [409, 'busy'],
      [429, 'tooMany'],
      [503, 'unavailable'],
    ] as const) {
      answering(status, 'nope')
      expect(await perform({ kind: 'reviewMode', chat: 'c', enabled: true, scope: 'clone' })).toEqual({
        ok: false,
        failure,
        status,
      })
      answering(status, 'nope')
      expect(await perform({ kind: 'reviewConfirm', chat: 'c' })).toEqual({
        ok: false,
        failure,
        status,
      })
    }
    unreachable()
    expect(await perform({ kind: 'reviewMode', chat: 'c', enabled: true, scope: 'clone' })).toEqual({
      ok: false,
      failure: 'network',
      status: null,
    })
  })
})

describe('per-chat profiles (pwa-parity S11, T13c)', () => {
  it('posts refresh, apply and confirm to their exact routes and bodies', async () => {
    const cases: { request: ActRequest; url: string; body: string }[] = [
      {
        request: { kind: 'profileRefresh', chat: 'chat-one' },
        url: 'api/profile/refresh',
        body: '{"chat":"chat-one"}',
      },
      {
        request: { kind: 'profileApply', chat: 'chat-one', profile: 'team', mode: 'default' },
        url: 'api/profile/apply',
        body: '{"chat":"chat-one","profile":"team","mode":"default"}',
      },
      {
        request: { kind: 'profileApply', chat: 'chat-one', profile: 'fast', mode: 'session' },
        url: 'api/profile/apply',
        body: '{"chat":"chat-one","profile":"fast","mode":"session"}',
      },
      {
        request: { kind: 'profileConfirm', chat: 'chat-one' },
        url: 'api/profile/confirm',
        body: '{"chat":"chat-one"}',
      },
    ]
    for (const entry of cases) {
      answering(200, '{"ok":true}')
      expect(await perform(entry.request)).toEqual({ ok: true, queued: false, stopped: false })
      expect(calls).toHaveLength(1)
      expect(calls[0].url).toBe(entry.url)
      expect(calls[0].init.method).toBe('POST')
      expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
      expect(calls[0].init.body).toBe(entry.body)
      expect(calls[0].init.body).not.toContain('token')
    }
  })

  it('accepts a 200 only with ok:true, refusing every other body', async () => {
    for (const body of ['{"ok":false}', '{}', '{"ok":"true"}', '{"ok":1}', 'not json']) {
      for (const request of [
        { kind: 'profileRefresh', chat: 'c' },
        { kind: 'profileApply', chat: 'c', profile: 'team', mode: 'session' },
        { kind: 'profileConfirm', chat: 'c' },
      ] satisfies ActRequest[]) {
        answering(200, body)
        expect(await perform(request)).toEqual({ ok: false, failure: 'refused', status: 200 })
      }
    }
  })

  it('maps the profile routes refusals and a dropped connection', async () => {
    for (const [status, failure] of [
      [400, 'refused'],
      [403, 'forbidden'],
      [404, 'gone'],
      [409, 'busy'],
      [429, 'tooMany'],
      [503, 'unavailable'],
    ] as const) {
      answering(status, 'nope')
      expect(
        await perform({ kind: 'profileApply', chat: 'c', profile: 'team', mode: 'default' }),
      ).toEqual({ ok: false, failure, status })
    }
    unreachable()
    expect(await perform({ kind: 'profileRefresh', chat: 'c' })).toEqual({
      ok: false,
      failure: 'network',
      status: null,
    })
  })

  it('refuses to send an apply whose profile is blank or whose mode is not one of the two wire values', async () => {
    answering(200, '{"ok":true}')
    expect(await perform({ kind: 'profileApply', chat: 'c', profile: '   ', mode: 'session' })).toEqual({
      ok: false,
      failure: 'refused',
      status: null,
    })
    expect(calls).toHaveLength(0)
    expect(
      await perform({
        kind: 'profileApply',
        chat: 'c',
        profile: 'team',
        mode: 'bogus' as 'session',
      }),
    ).toEqual({ ok: false, failure: 'refused', status: null })
    expect(calls).toHaveLength(0)
  })
})

describe('the safe settings actions (pwa-parity S11, T13b)', () => {
  const TERMINAL = {
    shell: 'auto' as const,
    font_size: 13,
    scrollback: 1000,
    cursor_blink: true,
    cursor_style: 'block' as const,
    right_click: 'smart' as const,
  }
  const EDITOR = {
    markdown_view: 'preview' as const,
    font_size: 13,
    tab_size: 2,
    word_wrap: false,
    highlight_limit_kb: 200,
  }

  it('posts every preference action to its exact route and body, then reads ok:true', async () => {
    const cases: { request: ActRequest; url: string; body: string }[] = [
      { request: { kind: 'settingsTheme', theme: 'light' }, url: 'api/settings/theme', body: '{"theme":"light"}' },
      {
        request: { kind: 'settingsFont', font: 'georgia', font_size: '125' },
        url: 'api/settings/font',
        body: '{"font":"georgia","font_size":"125"}',
      },
      { request: { kind: 'settingsLanguage', language: null }, url: 'api/settings/language', body: '{"language":null}' },
      { request: { kind: 'settingsLanguage', language: 'en' }, url: 'api/settings/language', body: '{"language":"en"}' },
      { request: { kind: 'settingsNotifications', mode: 'off' }, url: 'api/settings/notifications', body: '{"mode":"off"}' },
      { request: { kind: 'settingsTerminal', prefs: TERMINAL }, url: 'api/settings/terminal', body: JSON.stringify(TERMINAL) },
      { request: { kind: 'settingsTerminalReset' }, url: 'api/settings/terminal/reset', body: '{}' },
      { request: { kind: 'settingsEditor', prefs: EDITOR }, url: 'api/settings/editor', body: JSON.stringify(EDITOR) },
      { request: { kind: 'settingsEditorReset' }, url: 'api/settings/editor/reset', body: '{}' },
      { request: { kind: 'settingsPush', enabled: false }, url: 'api/settings/push', body: '{"enabled":false}' },
      {
        request: { kind: 'settingsPushRemove', id: 'Android · Chrome|1765000000000' },
        url: 'api/settings/push/remove',
        body: '{"id":"Android · Chrome|1765000000000"}',
      },
      { request: { kind: 'settingsPushTest' }, url: 'api/settings/push/test', body: '{}' },
      {
        request: { kind: 'settingsImport', document: { kind: 'gentle-desk-settings', schema: 1 } },
        url: 'api/settings/import',
        body: '{"kind":"gentle-desk-settings","schema":1}',
      },
    ]
    for (const entry of cases) {
      answering(200, '{"ok":true}')
      expect(await perform(entry.request)).toEqual({ ok: true, queued: false, stopped: false })
      expect(calls).toHaveLength(1)
      expect(calls[0].url).toBe(entry.url)
      expect(calls[0].init.method).toBe('POST')
      expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
      expect(calls[0].init.body).toBe(entry.body)
    }
  })

  it('accepts only an answer with ok:true, and maps settings refusals to typed failures', async () => {
    for (const body of ['{"ok":false}', '{}', '{"ok":"true"}', 'not json']) {
      answering(200, body)
      expect(await perform({ kind: 'settingsTheme', theme: 'dark' })).toEqual({
        ok: false,
        failure: 'refused',
        status: 200,
      })
    }
    for (const [status, failure, request] of [
      [400, 'refused', { kind: 'settingsImport', document: { kind: 'x' } }],
      [403, 'forbidden', { kind: 'settingsTheme', theme: 'dark' }],
      [404, 'gone', { kind: 'settingsPushRemove', id: 'Android|1' }],
      [429, 'tooMany', { kind: 'settingsPushTest' }],
      [503, 'unavailable', { kind: 'settingsPushTest' }],
    ] as const) {
      answering(status, 'nope')
      expect(await perform(request as ActRequest)).toEqual({ ok: false, failure, status })
    }
    unreachable()
    expect(await perform({ kind: 'settingsPush', enabled: true })).toEqual({
      ok: false,
      failure: 'network',
      status: null,
    })
  })
})

describe('the diagram render action (pwa-parity S12, T14)', () => {
  it('posts the exact source and theme to api/diagram and reads the SVG', async () => {
    const source = 'client -> server: hola "ñ" \u2192 🚀\nserver -> db: save'
    const svg = '<svg viewBox="0 0 10 10"><title>state</title></svg>'
    answering(200, JSON.stringify({ ok: true, svg }))

    const outcome = await perform({ kind: 'diagram', source, theme: 'dark' })

    expect(outcome).toEqual({ ok: true, queued: false, stopped: false, svg })
    expect(calls).toHaveLength(1)
    expect(calls[0].url).toBe('api/diagram')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(calls[0].init.body).toBe(JSON.stringify({ source, theme: 'dark' }))
  })

  it('accepts a 200 only with ok:true and a string svg', async () => {
    for (const body of [
      '{"ok":true}',
      '{"ok":true,"svg":null}',
      '{"ok":true,"svg":42}',
      '{"ok":false,"svg":"<svg/>"}',
      '{"svg":"<svg/>"}',
      'not json',
    ]) {
      answering(200, body)
      expect(await perform({ kind: 'diagram', source: 'a -> b', theme: 'light' })).toEqual({
        ok: false,
        failure: 'refused',
        status: 200,
      })
    }
  })

  it('maps every diagram refusal status to its failure and reads a dropped connection', async () => {
    for (const [status, failure] of [
      [424, 'unavailable'],
      [422, 'refused'],
      [503, 'busy'],
      [429, 'tooMany'],
      [400, 'refused'],
      [413, 'tooLong'],
    ] as const) {
      answering(status, 'a body the phone never shows')
      expect(await perform({ kind: 'diagram', source: 'a -> b', theme: 'light' })).toEqual({
        ok: false,
        failure,
        status,
      })
    }
    unreachable()
    expect(await perform({ kind: 'diagram', source: 'a -> b', theme: 'light' })).toEqual({
      ok: false,
      failure: 'network',
      status: null,
    })
  })
})

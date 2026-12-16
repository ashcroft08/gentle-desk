// Write to resume (phone-sessions S4, T3; artboard B, C1, D1, E, F1): the one flow
// the phone owns on its own - first `continue` the stored session, and only then
// deliver the text through the send action that already exists.
//
// Two rules, and they are why this is a module of its own:
//
// - the text is sent only when `continue` answered the chat it opened, so a
//   refusal never spends the user's message, and the caller keeps it exactly where
//   it was;
// - nothing is sent twice: one call is one `continue` and, at most, one send.
//
// The recorder below stands in for `act.ts`, which is where the wire lives.

import { describe, expect, it } from 'vitest'
import type { Act, ActOutcome, ActRequest } from './act'
import { resume } from './resume'

/** An `act` that answers each call from `answers` in order, recording every ask. */
function recorder(...answers: ActOutcome[]): { act: Act; seen: ActRequest[] } {
  const seen: ActRequest[] = []
  const queue = [...answers]
  const act: Act = async (request) => {
    seen.push(request)
    const next = queue.shift()
    if (next === undefined) throw new Error(`unexpected action: ${request.kind}`)
    return next
  }
  return { act, seen }
}

const OPENED: ActOutcome = {
  ok: true,
  queued: false,
  stopped: false,
  chat: 'session:C:\\sessions\\a.jsonl',
  state: 'opened',
}
const ALREADY: ActOutcome = { ...OPENED, state: 'already_open' }
const SENT: ActOutcome = { ok: true, queued: false, stopped: false }

describe('write to resume', () => {
  it('continues the session and only then sends the text to the chat it answered', async () => {
    const { act, seen } = recorder(OPENED, SENT)

    const done = await resume(act, 'a1b2c3', 'Ahora probá con 1200 px')

    expect(seen).toEqual([
      { kind: 'continue', session: 'a1b2c3' },
      { kind: 'send', chat: 'session:C:\\sessions\\a.jsonl', text: 'Ahora probá con 1200 px' },
    ])
    expect(done).toEqual({
      ok: true,
      chat: 'session:C:\\sessions\\a.jsonl',
      state: 'opened',
      sent: true,
    })
  })

  it('trims what is typed, so a box of spaces is a session opened without a message', async () => {
    const { act, seen } = recorder(OPENED)

    expect(await resume(act, 'a1b2c3', '   ')).toEqual({
      ok: true,
      chat: 'session:C:\\sessions\\a.jsonl',
      state: 'opened',
      sent: false,
    })
    expect(seen).toEqual([{ kind: 'continue', session: 'a1b2c3' }])
  })

  it('opens alone when "Just open" is what was tapped', async () => {
    const { act, seen } = recorder(ALREADY)

    const done = await resume(act, 'a1b2c3', null)

    expect(seen).toEqual([{ kind: 'continue', session: 'a1b2c3' }])
    expect(done).toEqual({
      ok: true,
      chat: 'session:C:\\sessions\\a.jsonl',
      state: 'already_open',
      sent: false,
    })
  })

  it('never sends the text when `continue` was refused, and keeps it with the caller', async () => {
    const { act, seen } = recorder({ ok: false, failure: 'cap', status: 409 })

    expect(await resume(act, 'a1b2c3', 'texto que se queda')).toEqual({
      ok: false,
      failure: 'cap',
      stage: 'continue',
    })
    expect(seen).toEqual([{ kind: 'continue', session: 'a1b2c3' }])
  })

  it('says which of the two steps failed, so the screen can word it', async () => {
    const { act, seen } = recorder(OPENED, { ok: false, failure: 'network', status: null })

    expect(await resume(act, 'a1b2c3', 'hola')).toEqual({
      ok: false,
      failure: 'network',
      stage: 'send',
    })
    // The chat exists now: a retry continues the same id again, which is
    // idempotent, and sends once.
    expect(seen.map((ask) => ask.kind)).toEqual(['continue', 'send'])
  })

  it('runs the prepare step with the chat it opened, before sending the text', async () => {
    const { act, seen } = recorder(OPENED, SENT)
    const steps: string[] = []
    const prepare = async (chat: string): Promise<boolean> => {
      steps.push(chat)
      return true
    }

    const done = await resume(act, 'a1b2c3', 'hola', prepare)

    expect(steps).toEqual(['session:C:\\sessions\\a.jsonl'])
    expect(seen).toEqual([
      { kind: 'continue', session: 'a1b2c3' },
      { kind: 'send', chat: 'session:C:\\sessions\\a.jsonl', text: 'hola' },
    ])
    expect(done).toEqual({
      ok: true,
      chat: 'session:C:\\sessions\\a.jsonl',
      state: 'opened',
      sent: true,
    })
  })

  it('stops before sending when the prepare step (attachments) refused', async () => {
    const { act, seen } = recorder(OPENED)

    const done = await resume(act, 'a1b2c3', 'hola', async () => false)

    expect(done).toEqual({ ok: false, failure: 'refused', stage: 'upload' })
    expect(seen).toEqual([{ kind: 'continue', session: 'a1b2c3' }])
  })

  it('refuses a continue answer that names no chat, because there is nowhere to send', async () => {
    const { act, seen } = recorder({ ok: true, queued: false, stopped: false })

    expect(await resume(act, 'a1b2c3', 'hola')).toEqual({
      ok: false,
      failure: 'refused',
      stage: 'continue',
    })
    expect(seen).toHaveLength(1)
  })
})

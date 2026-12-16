// Write to resume (phone-sessions S4; artboard B, C1, D1, E, F1): the one flow the
// phone owns on its own.
//
// A stored session has no "Continuar" button. Its dock is a DORMANT composer, and
// sending from it does two things in one step: it CONTINUES the session - which
// opens it as a chat on the computer, in the background (L3: the desktop's
// foreground chat does not change) - and, once the app answered the chat's id, it
// delivers that very text through the send action that already exists.
//
// The two rules this module exists for:
//
// - the text goes out only when `continue` answered the chat it opened. A refusal
//   (the live cap, a session that is gone, a computer that could not spawn the
//   chat) spends nothing: the caller keeps the text exactly where it was typed;
// - nothing is sent twice. One call is one `continue` and, at most, one send - and
//   `continue` itself is idempotent on the server, so a retry after a failed send
//   opens the same chat once.
//
// "Solo abrir" (Just open) is the same flow with no text: `continue` alone.

import type { Act, Failure } from './act'

/** What one resume did, or which of the two steps refused it. */
export type ResumeDone =
  | {
      ok: true
      /** The chat the session is open as: where the phone goes next. */
      chat: string
      /** Whether this opened it or found it open already (the toast's source). */
      state: 'opened' | 'already_open'
      /** Whether the typed text was delivered. */
      sent: boolean
    }
  | {
      ok: false
      failure: Failure
      /**
       * Which step stopped: the session was never opened, the attachments could
       * not be uploaded, or the text did not land.
       */
      stage: 'continue' | 'upload' | 'send'
    }

/** The success half of [`ResumeDone`]: what a screen draws the landing from. */
export type Resumed = Extract<ResumeDone, { ok: true }>

/**
 * A step between the continue and the send: the resume composer uses it to
 * upload held attachments to the chat the continue just named. `false` stops
 * the flow before anything is said in the session.
 */
export type ResumePrepare = (chat: string) => Promise<boolean>

/**
 * Opens `session` on the computer, and delivers `text` to it when there is text.
 *
 * `text` of `null` (or of nothing but spaces) is "Solo abrir": the session is
 * opened and nothing is said in it.
 */
export async function resume(
  act: Act,
  session: string,
  text: string | null,
  prepare?: ResumePrepare,
): Promise<ResumeDone> {
  const opened = await act({ kind: 'continue', session })
  if (!opened.ok) return { ok: false, failure: opened.failure, stage: 'continue' }
  // A 200 that names no chat leaves this flow nowhere to send, and the phone does
  // not invent one: `act.ts` already folds it to a refusal, and this is the belt.
  if (opened.chat === undefined) {
    return { ok: false, failure: 'refused', stage: 'continue' }
  }
  const chat = opened.chat
  if (opened.state === 'closed') {
    return { ok: false, failure: 'refused', stage: 'continue' }
  }
  const state = opened.state ?? 'opened'
  const said = (text ?? '').trim()
  if (said === '') return { ok: true, chat, state, sent: false }
  if (prepare !== undefined && !(await prepare(chat))) {
    return { ok: false, failure: 'refused', stage: 'upload' }
  }
  const sent = await act({ kind: 'send', chat, text: said })
  if (!sent.ok) return { ok: false, failure: sent.failure, stage: 'send' }
  return { ok: true, chat, state, sent: true }
}

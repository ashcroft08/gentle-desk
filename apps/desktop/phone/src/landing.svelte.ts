// The one line the phone says after a resume landed (phone-sessions S4; artboard
// C2, F1).
//
// A resume opens the stored session as a live chat on the computer and delivers
// what was typed, so the phone goes where the text went and, when it sent the
// message, says how it got there: a band over the chat when it opened it, a toast
// when the session was already open before the send. Opening alone - whether it
// started the chat or found it open - says nothing: the loading screen is the
// whole state while the rows arrive. The note is said once, for the chat it names,
// and only while the reader is looking at that chat.
//
// It is a rune module (the same shape as `composer/voice.svelte.ts`), called once
// during the component's init.
import type { PhoneCopy } from './copy'
import type { Resumed } from './resume'
import type { Route } from './routes'

/** One note: the chat it is about, its words, and the shape it is said in. */
type Note = { chat: string; text: string; kind: 'band' | 'toast' }

/** What one resume says, and where it takes the reader. */
export type LandingHost = {
  /** The open screen: the note is drawn only on the chat it names. */
  route: () => Route
  /** The words of the two cases, in the desktop's language (as every screen has). */
  copy: () => PhoneCopy
  /** The shell's own move: a resume lands on a live chat. */
  move: (next: Route, push: boolean) => void
}

export function createLanding(host: LandingHost) {
  let note = $state<Note | null>(null)

  /**
   * A resume landed (S4): the phone goes to the chat it answered - a live chat now,
   * with the composer of every chat. Only a message that was sent earns the note
   * (phone-loading-thumbs T4/S5): opening alone draws no already-open band or
   * toast, since the loading screen is already saying what is happening.
   */
  function landed(done: Resumed): void {
    if (done.sent) {
      const copy = host.copy()
      say(done.chat, copy.landedSent, done.state === 'already_open' ? 'toast' : 'band')
    }
    host.move({ kind: 'chat', chat: done.chat, view: 'chat' }, true)
  }

  /**
   * A new chat opened from the phone (phone-new-chat T3): the phone goes to the
   * chat the action answered and says the one line the artboard approved.
   */
  function opened(chat: string, text: string): void {
    say(chat, text, 'band')
    host.move({ kind: 'chat', chat, view: 'chat' }, true)
  }

  /** The one line the phone says after a resume, and it says it once. */
  function say(chat: string, text: string, kind: Note['kind']): void {
    note = { chat, text, kind }
    setTimeout(() => (note = null), 6000)
  }

  /** The line a resume landed with, while it is the chat the reader is looking at. */
  const said = $derived(lineOf(note, host.route(), 'band'))
  const toast = $derived(lineOf(note, host.route(), 'toast'))

  return {
    get said() {
      return said
    },
    get toast() {
      return toast
    },
    landed,
    opened,
  }
}

/** The note's words, when it is of `kind` and names the chat that is open. */
function lineOf(note: Note | null, here: Route, kind: Note['kind']): string | null {
  if (note === null || note.kind !== kind) return null
  if (here.kind !== 'chat') return null
  return here.chat === note.chat ? note.text : null
}

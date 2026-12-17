// What one chat's mark means for its composer: the parity rule of the migration
// (S2, T6) as plain data, so the component draws a decision instead of making
// one.
//
// One turn at a time. While a turn runs, or the chat's prompt waits for a free
// slot, the button is Stop; while the chat is opening or gone, Send is disabled
// and the line below the box says why. The text itself is never touched by any of it: a disabled Send
// keeps the draft, and the reducer refuses a prompt for exactly these states, so
// the view and the state tell the user the same story.
//
// The two reasons are the composer's own words, so they arrive in the copy
// dictionary of the language the composer is drawn in (0.2.0, S3/D4): this module
// keeps the rule, the dictionary keeps the words.

import type { ChatActivityMark } from '../contract/bindings'
import type { ComposerCopy } from './copy'

/** Which of the two actions the composer shows. */
export type ComposerMode = 'send' | 'stop'

export type ComposerState = {
  mode: ComposerMode
  /** Whether Send is disabled (drawn with `aria-disabled`, never taken away). */
  disabled: boolean
  /** Why Send is disabled, as the visible line Send is described by. */
  reason: string | null
  /** A prompt of this chat is already waiting for its turn to end (S3). */
  queued: boolean
}

/**
 * The composer for a chat with `mark` (its activity, `null` when idle), in the
 * language of `copy`.
 *
 * Working keeps Stop available AND leaves Send enabled: Enter queues the next
 * prompt for this chat while the running turn continues (S3). A chat that
 * already holds a queued prompt shows Stop too, but Send waits until that
 * queued prompt dispatches (one queued prompt per chat). Opening and Ended take
 * no prompt until ready; each says so. A finished reply and a pending dialog
 * change nothing here: both leave the composer ready for the next prompt.
 */
export function composerStateOf(mark: ChatActivityMark | null, copy: ComposerCopy): ComposerState {
  switch (mark) {
    case 'Working':
      return { mode: 'stop', disabled: false, reason: null, queued: false }
    case 'Queued':
      return { mode: 'stop', disabled: false, reason: null, queued: true }
    case 'Opening':
      return { mode: 'send', disabled: true, reason: copy.openingReason, queued: false }
    case 'Ended':
      return { mode: 'send', disabled: true, reason: copy.endedReason, queued: false }
    default:
      return { mode: 'send', disabled: false, reason: null, queued: false }
  }
}

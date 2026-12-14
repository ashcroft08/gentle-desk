// The word a copy control says while it is saying something, in one place for both
// of them (the Phone section's buttons and the reply's icon): the word of a copy
// that landed, the line of a copy that was refused, or nothing at all.
//
// It lives beside the thread's own words because the reply's copy is where the word
// first had to be spoken, and the settings pane already shares a thread module for
// the same reason (`settings/PhonePane.svelte` imports `thread/links`). It holds no
// rune of its own: the state it reads is the one the feedback timer keeps
// (`copy-feedback/feedback.svelte.ts`), and a component derives its word from it.
import type { CopyFeedbackCopy } from '../copy-feedback/copy'
import type { CopyFeedbackState } from '../copy-feedback/feedback.svelte'

/** What one copy control's live region says, from the state it is in. */
export function copySaid(state: CopyFeedbackState, words: CopyFeedbackCopy): string {
  if (state === 'copied') return words.copied
  if (state === 'failed') return words.failed
  return ''
}

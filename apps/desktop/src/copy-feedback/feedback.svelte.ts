// The one feedback timer every copy button shares, instead of a `setTimeout` per
// button: a copy is handed to the clipboard write, the answer decides the word, and
// the word leaves after `COPY_FEEDBACK_MS` on its own.
//
// The state lives here (a rune, so a component's template and its `$derived` words
// redraw in the tick the write answers), and the timer is this module's: a button
// that goes away while its word is still up clears it through `dispose`, so nothing
// keeps running behind a drawn nothing.
import { COPY_FEEDBACK_MS, copyToClipboard } from './copy'

/** What a copy button is saying right now. */
export type CopyFeedbackState = 'idle' | 'copied' | 'failed'

/** One copy button's feedback, as its component reads and drives it. */
export interface CopyFeedback {
  /** The word it is saying: nothing, the copy's, or the refusal's. */
  readonly state: CopyFeedbackState
  /** Hands `text` to the write and says what came back. */
  run(text: string): Promise<void>
  /** Drops a pending return: the button is gone. */
  dispose(): void
}

/**
 * One copy button's feedback. `write` is the clipboard path (the page's own by
 * default), so a component test can answer for the system instead of writing.
 */
export function createCopyFeedback(
  write: (text: string) => Promise<boolean> = copyToClipboard,
): CopyFeedback {
  let state = $state<CopyFeedbackState>('idle')
  let timer: ReturnType<typeof setTimeout> | null = null

  /** Ends the word that is up, timer and all. */
  function stop(): void {
    if (timer !== null) clearTimeout(timer)
    timer = null
  }

  return {
    get state(): CopyFeedbackState {
      return state
    },
    async run(text: string): Promise<void> {
      const landed = await write(text)
      // A second copy takes the whole word again, never the first one's remainder.
      stop()
      state = landed ? 'copied' : 'failed'
      timer = setTimeout(() => {
        state = 'idle'
        timer = null
      }, COPY_FEEDBACK_MS)
    },
    dispose: stop,
  }
}

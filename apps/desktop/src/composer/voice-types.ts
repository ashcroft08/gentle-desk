// The two types a dictation is built out of (voice-dictation T2), kept beside the
// rules so the rune module that implements them stays inside the house line cap.
//
// `DictationHost` is everything the module reads from the composer it belongs to -
// the child's voice slice, the chat on screen, the draft and the box - so the
// module never holds state of its own that the page also holds. `Dictation` is what
// the composer draws and the actions it can take: the mic's state, the recording's
// clock, the two notes, and the one card.
import type {
  VoiceDownloadView,
  VoiceErrorView,
  VoiceView_Serialize as VoiceView,
} from '../contract/bindings'
import type { ComposerCopy } from './copy'
import type { VoiceMode } from './voice'

/** What one composer gives its dictation: the slice, the draft and the box. */
export type DictationHost = {
  /** The child's voice slice for the chat on screen, as the last push left it. */
  voice: () => VoiceView | null
  /** The chat on screen, or `null` while none is. */
  chat: () => string | null
  /** The draft of that chat, and the one way to write it back. */
  draft: () => string
  write: (text: string) => void
  /** The box itself, for the caret it holds and the one it gets back. */
  box: () => HTMLTextAreaElement | null
  /** The words of the language the composer is drawn in. */
  copy: () => ComposerCopy
}

/** A dictation as the composer uses it: what to draw, and what a press does. */
export type Dictation = {
  /** Which of the mic's states this chat is in. */
  readonly mode: VoiceMode
  /** The recording's elapsed time as `m:ss`. */
  readonly elapsed: string
  /** The quiet note of the last dictation, or the recording's own hint. */
  readonly note: string | null
  /** Whether this webview runs on the platform whose runtime fix is named. */
  readonly windows: boolean
  /** Whether the mic takes a click at all: busy, or no chat to dictate into. */
  readonly disabled: boolean
  /** What the install or failure card draws, as one spread (sheets B, C, G, H). */
  readonly card: {
    mode: VoiceMode
    error: VoiceErrorView | null
    download: VoiceDownloadView | null
    windows: boolean
    onInstall: () => void
    onDecline: () => void
    onCancel: () => void
    onRetry: () => void
    onOpenDownload: () => void
  }
  press(): void
  install(): void
  decline(): void
  cancelInstall(): void
  retry(): void
  stop(): void
  cancel(): void
  /** The first key typed after a dictation landed retires its note. */
  typed(): void
  /** A chat change forgets the card, the note and the sequence already inserted. */
  reset(): void
}

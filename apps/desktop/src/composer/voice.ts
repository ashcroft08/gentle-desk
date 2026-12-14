// The composer's microphone, as plain rules (voice-dictation T2, S1, S3-S5).
//
// The child owns the microphone, the model and the recording; this module owns
// what the app draws and nothing else. It is pure on purpose: the states of the
// artboard (design/voice-dictation/01-composer-voice.html, sheets A-H), the one
// sentence per error code, an install's honest byte counts, the elapsed time of a
// recording and the insert that puts the transcript where the caret was are all
// decisions a test can read without a DOM, a child or a clock.
//
// Three facts of T1's contract shape everything below:
//
// - `VoiceView` is absent until the child answered anything, and absent is NOT
//   "not installed": the mic draws idle and its first click is what asks the
//   child (`voice_status`), which is why nothing here reads a status by itself;
// - a transcript arrives exactly ONCE, in the `voice_update` event that carries
//   it, and `VoiceView.seq` is the event's own number - so the insert is keyed by
//   that sequence and a push that repeats the same event inserts nothing twice;
// - the install's size is the child's `total_bytes`, never a number this module
//   guessed: the offer's "about 670 MB" is the artboard's own approximation
//   (S3/L5: the model alone is 670 478 772 bytes and the runtime adds more), and
//   every number drawn while installing comes from the child's bytes.
//
// Nothing here can send a prompt, start a turn or write to the child: the
// microphone only ever inserts text for the person to review (S1, S5, S6).
import type {
  VoiceDownloadView,
  VoiceErrorView,
  VoiceView_Serialize as VoiceView,
} from '../contract/bindings'
import type { VoiceCopy } from './voice-copy'

/** Which of the mic's states the composer draws (S4). */
export type VoiceMode = 'hidden' | 'idle' | 'offer' | 'installing' | 'recording' | 'transcribing' | 'error'

/** The one thing a failure's retry asks the child for. */
export type VoiceAction = 'status' | 'install' | 'start'

/** An install's progress, with `null` for a number the child has not reported. */
export type VoiceProgress = { done: number | null; total: number | null; percent: number | null }

/** Where the Microsoft page that fixes a missing runtime lives (S4, Windows). */
export const VC_RUNTIME_URL = 'https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist'

/**
 * The state `voice` draws, in `windows`.
 *
 * `offering` is the page's own choice - the artboard's install card is OPENED by
 * the mic and closed by "Not now" - and it only ever offers a model the child
 * said is missing. The five child states win over it, because the child's own
 * progress, recording and failure are what the user needs to see.
 */
export function voiceModeOf(
  voice: VoiceView | null,
  offering: boolean,
  windows: boolean,
): VoiceMode {
  if (voice === null) return 'idle' // nobody answered yet: the first click asks
  if (voice.installing) return 'installing'
  if (voice.recording) return 'recording'
  if (voice.transcribing) return 'transcribing'
  if (voice.error !== null) {
    // S4: an unsupported platform draws no button at all. On Windows the same code
    // is the native runtime gentle-pi does not check, so it is worth a card that
    // names the fix instead of a button that vanishes.
    if (voice.error === 'unavailable' && !windows) return 'hidden'
    return 'error'
  }
  if (!voice.installed && offering) return 'offer'
  return 'idle'
}

/** The mic's accessible name in `mode`, in the language of `copy`. */
export function micLabelOf(mode: VoiceMode, copy: VoiceCopy): string {
  switch (mode) {
    case 'hidden':
      return ''
    case 'recording':
      return copy.micStop
    case 'installing':
      return copy.micInstalling
    case 'transcribing':
      return copy.micTranscribing
    default:
      return copy.micIdle
  }
}

/** The bar an install draws, from the child's own byte counts (L5). */
export function voiceProgress(download: VoiceDownloadView | null): VoiceProgress {
  const done = download?.done_bytes ?? null
  const total = download?.total_bytes ?? null
  // A total of 0 is a count the child has not learned yet, not an empty download:
  // nothing is drawn for it rather than a percentage of a number that is not one.
  if (total === null || total <= 0) return { done, total: null, percent: null }
  const percent = Math.min(100, Math.max(0, Math.floor(((done ?? 0) / total) * 100)))
  return { done, total, percent }
}

/**
 * A byte count the way the artboard writes it: decimal units, rounded, because the
 * size is a context and not a measurement. The unit names are the same word in
 * both languages, so this is a format and stays outside the copy dictionary.
 */
export function formatBytes(bytes: number): string {
  const value = Math.max(0, Math.round(bytes))
  if (value >= 1_000_000_000) return `${(value / 1_000_000_000).toFixed(1)} GB`
  if (value >= 1_000_000) return `${Math.round(value / 1_000_000)} MB`
  if (value >= 1_000) return `${Math.round(value / 1_000)} kB`
  return `${value} B`
}

/** The recording's elapsed time as `m:ss` (the artboard's `0:07`). */
export function elapsedLabel(seconds: number): string {
  const whole = Math.max(0, Math.trunc(seconds) || 0)
  const minutes = Math.floor(whole / 60)
  const rest = whole % 60
  return `${minutes}:${String(rest).padStart(2, '0')}`
}

/** The draft with the transcript in it, and where the caret ends up. */
export type Dictation = { text: string; caret: number }

/** Whether `value` ends in whitespace (so no space is needed before more text). */
function endsOpen(value: string): boolean {
  return value === '' || /\s$/.test(value)
}

/** Whether `value` starts with whitespace. */
function startsOpen(value: string): boolean {
  return /^\s/.test(value)
}

/**
 * The transcript at the caret (S5): nothing the user typed is ever replaced, and
 * `caret` is where the box put it - `null` appends at the end, which is what a
 * recording started from an unfocused box means.
 *
 * One space goes between the two halves when neither side brought its own, so a
 * transcript never glues itself to the last word typed.
 */
export function insertDictation(draft: string, caret: number | null, text: string): Dictation {
  const at = caret === null ? draft.length : Math.min(Math.max(0, caret), draft.length)
  const before = draft.slice(0, at)
  const after = draft.slice(at)
  const gap = endsOpen(before) || startsOpen(text) ? '' : ' '
  const tail = after === '' || startsOpen(after) || /^[.,;:!?)]/.test(after) ? '' : ' '
  const head = before + gap + text
  return { text: head + tail + after, caret: head.length }
}

/**
 * The action a failure's "Try again" sends.
 *
 * A model that is missing or an install that failed is retried by installing; a
 * fix that lives outside the app (the platform, an install already running) is
 * checked by asking the child again; everything the microphone or the decoder did
 * is retried by starting a recording, which is the only thing that can tell
 * whether it works now.
 */
export function retryOf(code: VoiceErrorView): VoiceAction {
  switch (code) {
    case 'install-failed':
    case 'not-installed':
      return 'install'
    case 'unavailable':
    case 'already-installing':
    case 'already-installed':
      return 'status'
    default:
      return 'start'
  }
}

/** Whether this webview reports Windows (the one platform whose fix is named). */
export function windowsPlatform(userAgent: string): boolean {
  return /Windows/i.test(userAgent)
}

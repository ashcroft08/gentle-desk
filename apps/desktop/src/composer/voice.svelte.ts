// One chat's dictation, as the composer drives it (voice-dictation T2).
//
// The rules and the words live elsewhere (`./voice`, `./voice-copy`); what lives
// here is the state a running dictation needs and the component should not carry:
// the seconds of a recording, whether the install card is open, the click that
// asks the child and then does what its answer allows, the ONE insert of a
// delivered transcript and the caret it puts back.
//
// It is a rune module (the same shape as `i18n/language.svelte.ts`): the factory is
// called once during the component's own init, so every effect below belongs to
// that composer and ends with it.
//
// Nothing here can send a prompt: the transcript is written into the draft for
// review and nothing else (S1, S5, S6).
import { tick } from 'svelte'
import type { Dictation, DictationHost } from './voice-types'
import { openLink, voiceCancel, voiceInstall, voiceStart, voiceStatus, voiceStop } from '../bridge'
import { watchDictationKeys } from './voice-keys'
import {
  VC_RUNTIME_URL,
  elapsedLabel,
  insertDictation,
  retryOf,
  voiceModeOf,
  windowsPlatform,
  type VoiceAction,
} from './voice'

export function createDictation(host: DictationHost): Dictation {
  /** Whether the install card is OPENED by the page (the artboard's sheet B). */
  let offering = $state(false)
  /** A first click that must go on to record once the status answers. */
  let wanting = $state(false)
  /** The seconds a recording has run: only the app has a clock. */
  let seconds = $state(0)
  /** The caret a recording started from: the box gives way to the strip. */
  let caretAtRecord = $state<number | null>(null)
  /** The `voice_update` sequence whose transcript was already put in the box (L5). */
  let insertedSeq = $state<number | null>(null)
  /** The quiet note of the last dictation: what landed, or that it was cut. */
  let note = $state<string | null>(null)
  /** Where the caret goes once the box is drawn again, and for which chat. */
  let pendingCaret = $state<{ chat: string; at: number } | null>(null)

  /** Whether the platform whose runtime fix is named is the one this webview runs on. */
  const windows = windowsPlatform(typeof navigator === 'undefined' ? '' : navigator.userAgent)

  /**
   * Which of the mic's states this chat is in, from the child's own slice.
   *
   * `voice === null` - a child that never said anything about voice, or one that
   * does not serve it - draws the idle mic and NOT the install card: the button is
   * what asks, on its first click (S2).
   */
  const mode = $derived(voiceModeOf(host.voice(), offering, windows))

  /** The recording's elapsed time, as the strip reads it out (sheet D). */
  const elapsed = $derived(elapsedLabel(seconds))

  /** What the row says beside the mic: the recording's hint, then what landed. */
  const noteText = $derived(mode === 'recording' ? host.copy().voice.voiceRecordingHint : note)

  // The seconds of a running recording, counted once each and cleared when the
  // child says the recording is over.
  $effect(() => {
    if (mode !== 'recording') return
    seconds = 0
    const ticking = setInterval(() => {
      seconds += 1
    }, 1000)
    return () => clearInterval(ticking)
  })

  // A first click on a mic that knows nothing yet: the status is asked, and the
  // click goes on where the answer leads - record, when the model is there, or the
  // install card, when it is not. Nothing is assumed in the meantime.
  $effect(() => {
    const current = host.voice()
    if (current === null || !wanting) return
    wanting = false
    if (current.installed) start()
    else offering = true
  })

  // The transcript lands ONCE, keyed by the child's own event sequence (L5): the
  // update that delivered it is one event, and a later push - a status read that
  // keeps the one-shot it already delivered, a redraw - carries the same `seq` and
  // inserts nothing again.
  $effect(() => {
    const current = host.voice()
    const open = host.chat()
    if (current === null || open === null) return
    const transcript = current.transcript
    const seq = current.seq
    if (transcript === null || seq === null || seq === insertedSeq) return
    insertedSeq = seq
    keepDictation(open, transcript.text, transcript.truncated)
  })

  // The caret the insert names is put back once the box shows the new draft, with
  // the cursor after it: it waits for the flush that writes the draft, because that
  // write is what moves the cursor to the end.
  $effect(() => {
    const pending = pendingCaret
    if (pending === null) return
    pendingCaret = null
    void tick().then(() => {
      const element = host.box()
      if (element === null || host.chat() !== pending.chat) return
      element.focus()
      element.setSelectionRange(pending.at, pending.at)
    })
  })

  /**
   * The transcript into the draft (S5): the words the user typed stay where they
   * are, the text goes in where the caret was, and the quiet note says what
   * happened. Nothing is dispatched, so nothing is ever sent on its own (S1, S6).
   */
  function keepDictation(open: string, dictation: string, truncated: boolean): void {
    const landed = insertDictation(host.draft(), caretAtRecord, dictation)
    host.write(landed.text)
    caretAtRecord = null
    note = truncated ? host.copy().voice.voiceTruncated : host.copy().voice.voiceInserted
    pendingCaret = { chat: open, at: landed.caret }
  }

  /** Starts a recording from the caret the box holds right now (sheet D). */
  function start(): void {
    caretAtRecord = host.box()?.selectionStart ?? null
    note = null
    void voiceStart()
  }

  /** The mic's one click, in every state it can be in (sheets A-E, G). */
  function press(): void {
    switch (mode) {
      case 'hidden':
      case 'installing':
      case 'transcribing':
        return
      case 'recording':
        void voiceStop()
        return
      case 'offer':
        // The card is the page's own, so the mic closes what it opened.
        offering = false
        return
      case 'error':
        retry()
        return
      default: {
        const current = host.voice()
        if (current === null) {
          // Nothing is known yet: ask, and let the answer decide.
          wanting = true
          void voiceStatus()
          return
        }
        if (current.installed) start()
        else offering = true
      }
    }
  }

  /** The card's "Download and install": the only opt-in there is (S3). */
  function install(): void {
    offering = false
    void voiceInstall()
  }

  /** The failure card's one button, decided by the code that failed (S4). */
  function retry(): void {
    const action: VoiceAction = retryOf(host.voice()?.error ?? 'unknown')
    if (action === 'install') void voiceInstall()
    else if (action === 'status') void voiceStatus()
    else start()
  }

  // The artboard's two keys, for as long as this composer is on screen.
  $effect(() =>
    watchDictationKeys({
      recording: () => mode === 'recording',
      press,
      cancel: () => void voiceCancel(),
    }),
  )

  /** The card's own three: "Not now", the install's Cancel, and the runtime's
   * page (sheets B, C, G). */
  const decline = (): void => void (offering = false)
  const cancelInstall = (): void => void voiceCancel()
  const openDownload = (): void => void openLink(VC_RUNTIME_URL)

  return {
    get mode() {
      return mode
    },
    get disabled() {
      // The mic takes nothing while the child installs or transcribes, or while
      // there is no chat to dictate into (sheets C and E).
      return host.chat() === null || mode === 'installing' || mode === 'transcribing'
    },
    get card() {
      return {
        mode,
        error: host.voice()?.error ?? null,
        download: host.voice()?.download ?? null,
        windows,
        onInstall: install,
        onDecline: decline,
        onCancel: cancelInstall,
        onRetry: retry,
        onOpenDownload: openDownload,
      }
    },
    get elapsed() {
      return elapsed
    },
    get note() {
      return noteText
    },
    get windows() {
      return windows
    },
    press,
    install,
    decline,
    cancelInstall,
    retry,
    stop: () => void voiceStop(),
    cancel: () => void voiceCancel(),
    typed: () => void (note = null),
    reset: () => {
      offering = wanting = false
      note = null
      insertedSeq = null
      caretAtRecord = null
    },
  }
}

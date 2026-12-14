// The dictation's two keys (design/voice-dictation 01-composer-voice.html, sheets
// A and D), kept out of the rune module so it stays inside the house line cap.
//
// - `Ctrl+Shift+M` is the artboard's own shortcut: the same click the mic takes,
//   so a press starts or ends a dictation exactly as the button would;
// - `Escape` cancels a recording, and nothing else: while the box is drawn it keeps
//   the meaning the box gives it (stopping a running turn), which is why the
//   recording has to be asked about.
//
// A key the page already handled is left alone: the composer's own box prevents the
// default of the keys it owns, and this never overrides that.
export type DictationKeys = {
  /** Whether the child is recording right now. */
  recording: () => boolean
  /** The mic's own click. */
  press: () => void
  /** Discards the recording. */
  cancel: () => void
}

/** Listen for as long as the composer is on screen; the returned call stops it. */
export function watchDictationKeys(keys: DictationKeys): () => void {
  const pressed = (event: KeyboardEvent): void => {
    if (event.defaultPrevented) return
    if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === 'm') {
      event.preventDefault()
      keys.press()
      return
    }
    if (event.key === 'Escape' && keys.recording()) {
      event.preventDefault()
      keys.cancel()
    }
  }
  window.addEventListener('keydown', pressed)
  return () => window.removeEventListener('keydown', pressed)
}

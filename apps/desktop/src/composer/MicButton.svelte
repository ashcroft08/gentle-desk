<script lang="ts">
  // The composer's microphone (voice-dictation T2, S1, S4): the artboard's quiet
  // round button beside Send, in the three shapes it draws - idle, pressed (the
  // install card is open, sheet B) and mute while the child is busy (sheets C and E).
  // While the child records, the row gives way to the floating pill.
  //
  // Its glyph is the artboard's own `#mic` symbol, drawn here rather than added to
  // the shared icon set: it is this one control's mark, as the clip's is.
  // `aria-pressed` says which of the two toggles it is in, and a disabled mic is
  // drawn with `aria-disabled`, never taken away, so a keyboard or screen-reader
  // user still reaches the card that explains it.
  import { language } from '../i18n/language.svelte'
  import { composerCopy } from './copy'
  import { micLabelOf, type VoiceMode } from './voice'

  let {
    mode,
    disabled = false,
    onPress,
  }: {
    /** The state the child reports, as the composer reads it. */
    mode: VoiceMode
    /** Whether the button takes a click at all (busy, or no chat to dictate into). */
    disabled?: boolean
    /** The one action: start, stop, retry, or open and close the install card. */
    onPress: () => void
  } = $props()

  const copy = $derived(composerCopy(language.current))
  const label = $derived(micLabelOf(mode, copy.voice))
  const pressed = $derived(mode === 'recording' || mode === 'offer')
</script>

<button
  class="ib mic"
  class:chosen={mode === 'offer'}
  type="button"
  aria-label={label}
  aria-pressed={pressed ? 'true' : undefined}
  aria-disabled={disabled ? 'true' : undefined}
  onclick={onPress}
>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <rect x="9" y="3" width="6" height="11" rx="3" />
    <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
  </svg>
</button>

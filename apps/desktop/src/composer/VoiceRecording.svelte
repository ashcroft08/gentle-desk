<script lang="ts">
  // The recording pill (design/voice-recording-minimal/03-floating-pill.html):
  // it floats over the dimmed composer while the child records - the pulsing dot,
  // the elapsed time, the artboard's decorative bars, the cross that discards the
  // recording and the round stop that sends the audio to the child's own model.
  //
  // The bars are a drawing, not a measurement: the child's `voice_update` carries
  // no amplitude, so nothing here animates with the audio and nothing pretends to.
  // The pill names itself "Recording, 0:07" for a screen reader, which is where the
  // elapsed time is actually read out.
  import { language } from '../i18n/language.svelte'
  import { composerCopy } from './copy'

  let {
    elapsed,
    onCancel,
    onDone,
  }: {
    /** The recording's elapsed time, already as `m:ss`. */
    elapsed: string
    onCancel: () => void
    onDone: () => void
  } = $props()

  const voice = $derived(composerCopy(language.current).voice)

  /** The artboard's bars, at the heights it draws them. */
  const BARS = [8, 16, 22, 12, 18, 9, 20, 14, 6, 17, 11, 21]
</script>

<div class="rec" role="status" aria-label={voice.voiceRecordingLabel(elapsed)}>
  <span class="dot" aria-hidden="true"></span>
  <span class="time">{elapsed}</span>
  <span class="wave" aria-hidden="true">
    {#each BARS as height}<i style="height:{height}px"></i>{/each}
  </span>
  <button class="rec-x" type="button" aria-label={voice.voiceCancel} title={voice.voiceCancelTitle} onclick={onCancel}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
  </button>
  <button class="rec-stop" type="button" aria-label={voice.voiceStopLabel} title={voice.voiceStopLabel} onclick={onDone}>
    <span aria-hidden="true"></span>
  </button>
</div>

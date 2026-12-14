<script lang="ts">
  // The recording strip (design/voice-dictation/01-composer-voice.html, sheet D):
  // what the box draws INSTEAD of its text while the child records - the pulsing
  // dot, the elapsed time, the artboard's decorative bars, and the two ways out
  // (Cancel discards, Done sends the audio to the child's own model).
  //
  // The bars are a drawing, not a measurement: the child's `voice_update` carries
  // no amplitude, so nothing here animates with the audio and nothing pretends to.
  // The strip names itself "Recording, 0:07" for a screen reader, which is where
  // the elapsed time is actually read out.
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
  <button class="btn" type="button" onclick={onCancel}>{voice.voiceCancel}</button>
  <button class="btn stop" type="button" onclick={onDone}>{voice.voiceDone}</button>
</div>

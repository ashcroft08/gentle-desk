<script lang="ts">
  // The dictation's own part of the composer row (design/voice-dictation sheets
  // D, E, F): the one line a recording or a transcription says, the flexible space,
  // and the microphone itself.
  //
  // The line and the mic are one unit because they answer each other: while the
  // child records, the line says how to finish; while it transcribes, the line is
  // the spinner's own words; after a dictation lands, the line says what it did.
  // Nothing here decides anything - the state and the words arrive from
  // `./voice.svelte` and `./voice-copy`.
  import { language } from '../i18n/language.svelte'
  import { composerCopy } from './copy'
  import MicButton from './MicButton.svelte'
  import type { VoiceMode } from './voice'

  let {
    mode,
    note = null,
    disabled = false,
    onPress,
  }: {
    /** The mic's state, as the composer reads it from the child. */
    mode: VoiceMode
    /** What the line says beside the mic, `null` for nothing. */
    note?: string | null
    /** Whether the mic takes a click at all (busy, or no chat to dictate into). */
    disabled?: boolean
    onPress: () => void
  } = $props()

  const voice = $derived(composerCopy(language.current).voice)
</script>

{#if mode === 'transcribing'}
  <!-- Sheet E: the spinner and the one line, until the text arrives. -->
  <span class="spin" aria-hidden="true"></span>
  <span class="note" role="status">{voice.voiceTranscribing}</span>
{:else if note !== null}
  <!-- Sheets D and F: how to finish, and what the dictation did. -->
  <span class="note" role="status">{note}</span>
{/if}
<span class="grow"></span>
{#if mode !== 'hidden'}
  <MicButton {mode} {disabled} {onPress} />
{/if}

<script lang="ts">
  // The card a dictation draws ABOVE the composer box (design/voice-dictation/
  // 01-composer-voice.html, sheets B, C, G, H): the install offer, the install's
  // progress, and the one sentence a failure gets.
  //
  // Every number of the progress comes from the child's own `voice_update` bytes
  // (`done_bytes`/`total_bytes`, L5): a total it has not reported yet draws no
  // percentage and no line at all, instead of a number this card made up. The size
  // the OFFER names is the artboard's approximation ("about 670 MB"), because
  // before an install starts the child has no total to give (S3/L5).
  //
  // Nothing here dismisses a failure on its own and nothing hides one: the child
  // clears its code on the next successful action, which is exactly what the card's
  // one button asks for.
  import { language } from '../i18n/language.svelte'
  import type { VoiceDownloadView, VoiceErrorView } from '../contract/bindings'
  import { composerCopy } from './copy'
  import { formatBytes, voiceProgress, type VoiceMode } from './voice'

  let {
    mode,
    error = null,
    download = null,
    windows = false,
    onInstall,
    onDecline,
    onCancel,
    onRetry,
    onOpenDownload,
  }: {
    /** The composer's own state: only four of them draw a card. */
    mode: VoiceMode
    /** The child's failure CODE, when there is one. */
    error?: VoiceErrorView | null
    /** The bytes of an install in flight, present-and-null when none runs. */
    download?: VoiceDownloadView | null
    /** Whether the platform whose runtime fix is named is the one this webview runs on. */
    windows?: boolean
    onInstall: () => void
    onDecline: () => void
    onCancel: () => void
    onRetry: () => void
    onOpenDownload: () => void
  } = $props()

  const voice = $derived(composerCopy(language.current).voice)
  const progress = $derived(voiceProgress(download))
  const sentence = $derived(voice.voiceError(error ?? 'unknown', windows))
  /** The Windows runtime is the one failure whose fix has a page of its own. */
  const offersDownload = $derived(windows && error === 'unavailable')
</script>

{#if mode === 'offer'}
  <div class="voice-card" role="dialog" aria-label={voice.voiceOfferTitle}>
    <h4>{voice.voiceOfferTitle}</h4>
    <p>{voice.voiceOfferBody}</p>
    <div class="acts">
      <button class="btn pri" type="button" onclick={onInstall}>{voice.voiceOfferAccept}</button>
      <button class="btn" type="button" onclick={onDecline}>{voice.voiceOfferDecline}</button>
    </div>
  </div>
{:else if mode === 'installing'}
  <div class="voice-card" role="status" aria-label={voice.voiceInstallingTitle}>
    <h4>{voice.voiceInstallingTitle}</h4>
    <div class="prog" aria-hidden="true"><i style="width:{progress.percent ?? 0}%"></i></div>
    {#if progress.done !== null && progress.total !== null}
      <div class="meta">
        <span>{voice.voiceBytes(formatBytes(progress.done), formatBytes(progress.total))}</span>
        <span>{voice.voicePercent(progress.percent ?? 0)}</span>
      </div>
    {/if}
    <div class="acts">
      <button class="btn" type="button" onclick={onCancel}>{voice.voiceCancel}</button>
    </div>
  </div>
{:else if mode === 'error'}
  <div class="voice-card warn" role="alert">
    <h4>{sentence.title}</h4>
    <p>{sentence.body}</p>
    <div class="acts">
      {#if offersDownload}
        <button class="btn pri" type="button" onclick={onOpenDownload}>
          {voice.voiceOpenDownload}
        </button>
      {/if}
      <button class="btn" class:pri={!offersDownload} type="button" onclick={onRetry}>
        {voice.voiceRetry}
      </button>
    </div>
  </div>
{/if}

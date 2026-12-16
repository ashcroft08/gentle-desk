<script lang="ts">
  // The composer of a stored session (phone-sessions S4; phone-polish T5;
  // phone-chat-states T1/S4): the same composer as the chat - shared
  // `ComposerEntry` with the clip, the attachment strip and previews, the
  // growing box, the send button and the attachment warning - with the
  // read-only screen's hint under it.
  //
  // The one primary open action is the preview strip's "Cargar todo" above the
  // thread, so the dock draws no second one: writing here and sending opens the
  // saved session on the computer and delivers that text into it. The flow
  // (`resumeFlow.svelte.ts`) owns the session, the draft and the attachments so
  // the strip and this dock act on the very same one; a refusal is one sentence
  // and one action, and nothing is cleared on any refusal.
  import type { LanguageView } from '../../../src/phone/contract'
  import { attachmentCopy } from '../attachments/copy'
  import ComposerEntry from './ComposerEntry.svelte'
  import { composerCopy } from './copy'
  import type { createResumeFlow } from './resumeFlow.svelte'

  let {
    flow,
    language,
    hint,
  }: {
    /** The one flow shared with the preview strip above the thread (or the card). */
    flow: ReturnType<typeof createResumeFlow>
    language: LanguageView
    /** The line under the composer when the screen words it differently (T2/S5). */
    hint?: string
  } = $props()

  const copy = $derived(composerCopy(language))
  const attachCopy = $derived(attachmentCopy(language))
</script>

<div class="pwa-dock" class:pwa-warn={flow.failure !== null}>
  {#if flow.failure !== null}
    <div class="pwa-refuse" role="alert">
      <span class="pwa-ic" aria-hidden="true">!</span>
      <p>{copy.refusals[flow.failure]}</p>
    </div>
    <button class="pwa-act" type="button" onclick={() => flow.retry()}>{copy.retry}</button>
  {/if}
  <ComposerEntry
    {attachCopy}
    attachments={flow.attachments}
    label={copy.resumePlaceholder}
    placeholder={copy.resumePlaceholder}
    bind:draft={flow.draft}
    onSend={() => void flow.send()}
  >
    {#snippet actions()}
      <button
        class="pwa-sendb"
        type="button"
        aria-label={flow.busy === 'send' ? copy.opening : copy.resumeSend}
        disabled={!flow.canSend}
        onclick={() => void flow.send()}
      >
        {#if flow.busy === 'send'}
          <span class="pwa-spin" aria-hidden="true"></span>
        {:else}
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M6 11l6-6 6 6" /></svg>
        {/if}
      </button>
    {/snippet}
    {#snippet status()}
      {#if flow.attachments.uploading > 0}
        <p class="pwa-hint" role="status">
          {attachCopy.uploading(flow.attachments.uploading, flow.attachments.items.length)}
        </p>
      {:else if flow.busy !== null}
        <p class="pwa-hint" role="status">{copy.opening}</p>
      {:else}
        <p class="pwa-hint">{hint ?? copy.resumeHint}</p>
      {/if}
    {/snippet}
  </ComposerEntry>
</div>

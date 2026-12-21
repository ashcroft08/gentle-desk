<script lang="ts">
  // The chat's composer tuning (pwa-parity S6): a quiet bar under the thread
  // that names the chat's model and effort and shows its context use, and the
  // sheet that changes them. Everything comes from the chat's OWN snapshot
  // (`detail.composer`): the model list and the thinking levels its child
  // answered, the level in force and the context reading. "Update options" asks
  // the chat's child for them again (`chatComposer`); picking a model or a level
  // sends `chatModel` / `chatEffort` for this chat and nothing else - the desktop
  // window does not move to it. A refusal is one line of the composer's own
  // sentences; nothing is shown as done before the server said so.
  import type { PhoneChatDetailView_Serialize as Detail } from '../../../src/phone/contract'
  import Icon from '../../../src/icons/Icon.svelte'
  import IconButton from '../chrome/IconButton.svelte'
  import Sheet from '../chrome/Sheet.svelte'
  import { perform, type Act, type ActRequest, type Failure } from '../act'
  import { composerCopy } from './copy'
  import type { TuneCopy } from './tuneCopy'

  let {
    detail,
    copy,
    act = perform,
  }: {
    detail: Detail
    copy: TuneCopy
    act?: Act
  } = $props()

  const words = $derived(composerCopy(detail.chrome.language))
  const composer = $derived(detail.composer)
  const currentModel = $derived(composer.model)
  const percent = $derived(composer.context?.percent ?? null)
  const modelLabel = $derived(currentModel?.name ?? copy.unknown)
  const effortLabel = $derived(composer.thinking_level ?? copy.unknown)
  const contextLabel = $derived(
    percent === null ? null : copy.contextUse(String(Math.round(percent))),
  )
  let open = $state(false)
  let busy = $state<string | null>(null)
  let failure = $state<Failure | null>(null)

  function isCurrent(provider: string, modelId: string): boolean {
    return currentModel?.provider === provider && currentModel?.model_id === modelId
  }

  /** Sends one tuning action; a refused answer is one line and keeps the sheet. */
  async function send(key: string, request: ActRequest, close: boolean): Promise<void> {
    if (busy !== null) return
    busy = key
    failure = null
    const outcome = await act(request)
    busy = null
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    if (close) open = false
  }
</script>

<div class="pwa-tune">
  <button
    class="pwa-tune-btn"
    type="button"
    aria-label={`${copy.label}: ${modelLabel} · ${effortLabel}`}
    onclick={() => (open = true)}
  >
    {modelLabel} · {effortLabel}
  </button>
  {#if contextLabel !== null}
    <span class="pwa-tune-ctx">{contextLabel}</span>
  {/if}
</div>

{#if open}
  <Sheet labelledby="pwa-tune-title" sheetClass="pwa-sheet-tune" onClose={() => (open = false)}>
    <div class="pwa-tune-head">
      <h2 class="pwa-sheet-t" id="pwa-tune-title">{copy.label}</h2>
      <IconButton
        icon="restart"
        label={busy === 'refresh' ? copy.refreshing : copy.refresh}
        disabled={busy !== null}
        onclick={() => void send('refresh', { kind: 'chatComposer', chat: detail.chat.id }, false)}
      />
      <IconButton icon="x" label={copy.close} disabled={busy !== null} onclick={() => (open = false)} />
    </div>
    <div class="pwa-tune-body">
      <div class="pwa-lbl">{copy.model}</div>
      {#if composer.models.length === 0}
        <p class="pwa-sheet-p">{copy.noModels}</p>
      {:else}
        <div class="pwa-wslist" role="radiogroup" aria-label={copy.model}>
          {#each composer.models as choice (`${choice.provider}/${choice.model_id}`)}
            <button
              class="pwa-ws-row"
              type="button"
              role="radio"
              aria-checked={isCurrent(choice.provider, choice.model_id)}
              disabled={busy !== null}
              onclick={() =>
                void send(
                  'model',
                  {
                    kind: 'chatModel',
                    chat: detail.chat.id,
                    provider: choice.provider,
                    model_id: choice.model_id,
                  },
                  true,
                )}
            >
              <span class="pwa-ws-label">{choice.name}</span>
              {#if isCurrent(choice.provider, choice.model_id)}
                <span class="pwa-check" aria-hidden="true"><Icon name="check" size={18} /></span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
      <div class="pwa-lbl">{copy.effort}</div>
      {#if composer.thinking_levels.length === 0}
        <p class="pwa-sheet-p">{copy.noLevels}</p>
      {:else}
        <div class="pwa-wslist" role="radiogroup" aria-label={copy.effort}>
          {#each composer.thinking_levels as level (level)}
            <button
              class="pwa-ws-row"
              type="button"
              role="radio"
              aria-checked={composer.thinking_level === level}
              disabled={busy !== null}
              onclick={() =>
                void send('effort', { kind: 'chatEffort', chat: detail.chat.id, level }, true)}
            >
              <span class="pwa-ws-label">{level}</span>
              {#if composer.thinking_level === level}
                <span class="pwa-check" aria-hidden="true"><Icon name="check" size={18} /></span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
      {#if failure !== null}
        <p class="pwa-note-warn" role="alert">{words.refusals[failure]}</p>
      {/if}
    </div>
  </Sheet>
{/if}

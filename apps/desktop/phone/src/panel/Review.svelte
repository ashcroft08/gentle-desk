<script lang="ts">
  // The Panel tab's Revisión section (pwa-parity S9): the live review status,
  // the effective mode and its source, the two stored scopes and their switches,
  // the child's confirmation box and its applied/refused wording. The token
  // never reaches the phone: Confirm sends the chat alone.
  import type { PanelReviewView_Serialize as ReviewView } from '../../../src/phone/contract'
  import { reviewStatus } from '../../../src/panel/format'
  import type { Act, ActRequest } from '../act'
  import IconButton from '../chrome/IconButton.svelte'
  import type { PanelWords } from './copy'

  let {
    chat,
    review,
    act,
    copy,
  }: { chat: string; review: ReviewView | null; act: Act; copy: PanelWords } = $props()

  const change = $derived(review?.change ?? null)
  const status = $derived(reviewStatus(review))
  let sending = $state(false)
  let declined = $state<string | null>(null)
  let failed = $state(false)

  const key = $derived(
    change?.status === 'confirmation-required'
      ? `${change.title ?? ''}\n${change.message ?? ''}\n${change.enabled ?? ''}\n${change.scope ?? ''}`
      : null,
  )
  const asking = $derived(key !== null && key !== declined)
  const childRefusal = $derived(
    change?.status === 'refused'
      ? change.error === 'review_mode_busy'
        ? copy.review.refused.busy
        : change.error === 'review_unavailable'
          ? copy.review.refused.unavailable
          : copy.review.refused.other
      : null,
  )
  const refusal = $derived(childRefusal ?? (failed ? copy.review.sendFailed : null))
  const applied = $derived(
    change?.status === 'applied'
      ? change.changed === false
        ? copy.review.unchanged
        : copy.review.applied
      : null,
  )
  const rows = $derived.by(() => {
    if (review === null) return []
    // rdd-status S3: the repository row reports this repository's effective
    // state and, with no stored `clone` setting, the layer that decided it; its
    // button writes the `clone` override that flips that effective state.
    const ownClone = review.clone === 'enabled' || review.clone === 'disabled'
    const cloneState = ownClone
      ? review.clone
      : review.effective === 'unknown'
        ? 'unknown'
        : review.effective
    const cloneOrigin =
      ownClone || review.effective === 'unknown'
        ? null
        : copy.review.origin[review.source ?? 'unknown']
    return [
      {
        key: 'clone' as const,
        label: copy.review.cloneRow,
        state: cloneState,
        origin: cloneOrigin,
        /** `true` turns on, `false` turns off, `null` sends nothing. */
        enables: review.effective === 'unknown' ? null : review.effective !== 'enabled',
      },
      {
        key: 'global' as const,
        label: copy.review.globalRow,
        state: review.global ?? 'unknown',
        origin: null,
        enables: (review.global ?? 'unknown') !== 'enabled',
      },
    ]
  })

  async function run(request: ActRequest, clearDeclined: boolean): Promise<void> {
    if (sending) return
    sending = true
    failed = false
    if (clearDeclined) declined = null
    const outcome = await act(request)
    failed = !outcome.ok
    sending = false
  }

  function toggle(scope: 'clone' | 'global', enabled: boolean): void {
    void run({ kind: 'reviewMode', chat, enabled, scope }, true)
  }

  function confirm(): void {
    void run({ kind: 'reviewConfirm', chat }, false)
  }

  function cancel(): void {
    declined = key
  }
</script>

{#if review === null}
  <p class="pwa-panel-empty">{copy.emptyReview}</p>
{:else}
  <div class="pwa-panel-review">
    {#if status !== null}
      <p class="pwa-panel-line">
        <span class="pwa-panel-strong">{status.label}</span>
        {#if status.scope !== null}
          <span class="pwa-panel-quiet">{status.scope}</span>
        {/if}
      </p>
    {/if}
    <p class="pwa-panel-line">
      <span class="pwa-panel-strong">{copy.reviewEffective[review.effective]}</span>
      <span class="pwa-panel-quiet">{copy.reviewSource[review.source]}</span>
    </p>
    <div class="pwa-panel-switch">
      <h3 class="pwa-panel-heading">{copy.review.heading}</h3>
      <p class="pwa-panel-quiet">{copy.review.effective[review.effective]}</p>
      {#each rows as row (row.key)}
        <div class="pwa-panel-row">
          <span class="pwa-panel-row-label">{row.label}</span>
          <span class="pwa-panel-state">
            {copy.review.states[row.state]}
            {#if row.origin !== null}
              <span class="pwa-panel-quiet">{row.origin}</span>
            {/if}
          </span>
          <IconButton
            icon={row.enables === false ? 'x' : 'check'}
            label={row.enables === false ? copy.review.disable : copy.review.enable}
            disabled={sending || row.enables === null}
            onclick={() => row.enables !== null && toggle(row.key, row.enables)}
          />
        </div>
      {/each}
      <p class="pwa-panel-hint">{copy.review.hint}</p>
      {#if asking && change !== null}
        <div
          class="pwa-panel-confirm"
          role="alertdialog"
          aria-label={change.title ?? copy.review.heading}
        >
          <p class="pwa-panel-confirm-title">{change.title ?? ''}</p>
          <p class="pwa-panel-confirm-msg">{change.message ?? ''}</p>
          <div class="pwa-panel-confirm-row">
            <button
              class="pwa-panel-btn pwa-panel-primary"
              type="button"
              disabled={sending}
              onclick={confirm}
            >
              {copy.review.confirm}
            </button>
            <button
              class="pwa-panel-btn pwa-panel-quietbtn"
              type="button"
              disabled={sending}
              onclick={cancel}
            >
              {copy.review.cancel}
            </button>
          </div>
        </div>
      {/if}
      {#if applied !== null}
        <p class="pwa-panel-ok" role="status">{applied}</p>
      {/if}
      {#if refusal !== null}
        <p class="pwa-panel-refused" role="alert">{refusal}</p>
      {/if}
    </div>
  </div>
{/if}

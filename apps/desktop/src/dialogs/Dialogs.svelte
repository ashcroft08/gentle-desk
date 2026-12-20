<script lang="ts">
  // Where an extension question appears: in the composer's own place in the chat
  // dock, as a non-modal question surface (the gentle-shell-gpui placement, made
  // coherent with gentle-desk's composer). The card sits in the dock flow, so the
  // thread and its answer stay readable and scrollable while the question waits;
  // the composer stays mounted but hidden underneath while the question waits.
  //
  // Three rules live here, because all four kinds share them:
  //
  // - Escape and Cancel answer `cancelled`. Clicking outside does NOT: the
  //   extension is blocked until the user really answers, as in iced, where the
  //   dialog had no way out but its own buttons.
  // - One answer per dialog. Rust drops a dialog it just answered, so the next
  //   push proves the answer landed; if it arrives before the answer is on the
  //   wire, a second click is dropped here instead of reaching the child twice.
  // - The dialog id is what the four components are keyed by, so a different
  //   question starts with an empty field even though the host stays mounted.
  import { tick } from 'svelte'
  import { dispatchIntent } from '../bridge'
  import type { DialogAnswer, DialogView } from '../contract/bindings'
  import { answerIntent, CANCELLED } from './answer'
  import ConfirmDialog from './ConfirmDialog.svelte'
  import EditorDialog from './EditorDialog.svelte'
  import InputDialog from './InputDialog.svelte'
  import SelectDialog from './SelectDialog.svelte'

  let { dialog }: { dialog: DialogView | null } = $props()

  let card = $state<HTMLElement | null>(null)

  /** The dialog this host has already answered, if it still waits for the push. */
  let answered = $state<string | null>(null)

  // A slice with no dialog, or another one, proves the last answer landed.
  $effect(() => {
    if (dialog === null || dialog.id !== answered) answered = null
  })

  function send(answer: DialogAnswer): void {
    if (dialog === null || answered === dialog.id) return
    answered = dialog.id
    void dispatchIntent(answerIntent(dialog, answer))
  }

  // Keep the keyboard in the card after the composer's own focus effect runs.
  $effect(() => {
    const id = dialog?.id ?? null
    if (id === null) return
    void tick().then(() => {
      if (dialog?.id !== id || card === null) return
      if (card.contains(document.activeElement)) return
      const first = card.querySelector<HTMLElement>('input, textarea, button:not([disabled])')
      ;(first ?? card).focus()
    })
  })

  function escapeKey(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return
    event.preventDefault()
    send(CANCELLED)
  }
</script>

<svelte:window onkeydown={escapeKey} />
{#if dialog !== null}
  <div
    class="dlg ask-card {dialog.kind === 'Select' ? 'wide' : ''}"
    role="dialog"
    aria-modal="false"
    aria-label={dialog.title}
    tabindex="-1"
    bind:this={card}
  >
    {#key dialog.id}
      {#if dialog.kind === 'Confirm'}
        <ConfirmDialog {dialog} onAnswer={send} />
      {:else if dialog.kind === 'Select'}
        <SelectDialog {dialog} onAnswer={send} />
      {:else if dialog.kind === 'Input'}
        <InputDialog {dialog} onAnswer={send} />
      {:else}
        <EditorDialog {dialog} onAnswer={send} />
      {/if}
    {/key}
  </div>
{/if}

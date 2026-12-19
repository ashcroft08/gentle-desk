<script lang="ts">
  // The Engram delete confirmation: the question is the title, one consequence
  // line names what goes and says it is permanent, Cancel opens focused and the
  // destructive answer is last. Cancel, Escape and the backdrop send nothing.
  import { Dialog } from 'bits-ui'
  import type { EngramCopy } from './copy'
  import type { DeleteTarget } from './target'

  let {
    open = $bindable(false),
    copy,
    target,
    onDelete,
  }: {
    open?: boolean
    copy: EngramCopy
    target: DeleteTarget | null
    onDelete: () => Promise<void>
  } = $props()

  let busy = $state(false)
  let cancel = $state<HTMLButtonElement | null>(null)

  const title = $derived(
    target === null
      ? ''
      : target.kind === 'project'
        ? copy.deleteProjectTitle(target.name)
        : copy.deleteObservationTitle(target.title),
  )
  const line = $derived(
    target === null
      ? ''
      : target.kind === 'project'
        ? copy.deleteProjectLine(target.observations, target.prompts, target.sessions)
        : copy.deleteObservationLine,
  )
  const confirmLabel = $derived(
    target !== null && target.kind === 'observation'
      ? copy.deleteObservationConfirm
      : copy.deleteProjectConfirm,
  )

  $effect(() => {
    if (open) {
      busy = false
      cancel?.focus()
    }
  })

  async function remove(): Promise<void> {
    if (busy) return
    busy = true
    await onDelete()
    open = false
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Portal>
    <Dialog.Overlay class="ovl" />
    <Dialog.Content class="dlg" onOpenAutoFocus={(event) => event.preventDefault()}>
      <Dialog.Title class="dt">{title}</Dialog.Title>
      <Dialog.Description class="why">{line}</Dialog.Description>
      <div class="acts">
        <button class="btn" type="button" bind:this={cancel} onclick={() => (open = false)}>
          {copy.cancel}
        </button>
        <button class="btn d" type="button" disabled={busy} onclick={remove}>{confirmLabel}</button>
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

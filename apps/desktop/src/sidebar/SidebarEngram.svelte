<script lang="ts">
  // The sidebar footer's Engram button and its viewer modal (engram-view, S1).
  // The button lives in the footer beside the Settings gear; the modal opens
  // over the app with or without a chat, and closing returns focus to the button.
  import { tick } from 'svelte'
  import Icon from '../icons/Icon.svelte'
  import ViewModal from '../dialogs/ViewModal.svelte'
  import EngramView from '../engram/EngramView.svelte'
  import { engramCopy } from '../engram/copy'
  import { language } from '../i18n/language.svelte'

  let { label, folder }: { label: string; folder: string | null } = $props()

  let open = $state(false)
  let button = $state<HTMLButtonElement | null>(null)
  const copy = $derived(engramCopy(language.current))

  function close(): void {
    open = false
    void tick().then(() => button?.focus())
  }
</script>

<button
  class="ic"
  type="button"
  bind:this={button}
  aria-label={label}
  title={label}
  data-view-toggle="engram"
  onclick={() => (open = true)}
>
  <Icon name="brain" />
</button>
<ViewModal bind:open title={copy.title} closeLabel={copy.close} titleLarge engramWide onClose={close}>
  <EngramView active={open} {folder} />
</ViewModal>

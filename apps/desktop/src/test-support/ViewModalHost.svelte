<script lang="ts">
  // A test host for the shared view modal: it owns the open state so the modal's
  // own close (its control, Escape) can be observed without the whole app.
  import ViewModal from '../dialogs/ViewModal.svelte'

  let { onClose = () => {} }: { onClose?: () => void } = $props()
  let open = $state(true)
</script>

<ViewModal bind:open title="Usage" closeLabel="Close" {onClose}>
  <p>Modal body</p>
</ViewModal>

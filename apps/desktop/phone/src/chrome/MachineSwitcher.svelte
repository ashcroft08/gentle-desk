<script lang="ts">
  // The header machine selector (phone-hub T5c, S1-S3): this machine plus every
  // paired machine, the persisted choice, and the fixed 503/504 message of a
  // selected machine while staying usable to go back to this machine.
  import {
    chooseMachine,
    machineList,
    machineNotice,
    selectedMachine,
  } from '../machines.svelte'
  import type { PhoneCopy } from '../copy'

  let { copy }: { copy: PhoneCopy } = $props()

  const machines = $derived(machineList())
  const selected = $derived(selectedMachine())
  const notice = $derived(machineNotice())

  function pick(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value
    chooseMachine(value === '' ? null : value)
  }
</script>

{#if machines.length > 0}
  <div class="pwa-machine">
    <select
      class="pwa-machine-select"
      aria-label={copy.machineLabel}
      value={selected ?? ''}
      onchange={pick}
    >
      <option value="">{copy.thisMachine}</option>
      {#each machines as machine (machine.id)}
        <option value={machine.id}>{machine.name}</option>
      {/each}
    </select>
    {#if notice !== null}
      <p class="pwa-machine-note" role="status">
        {notice === 'unavailable' ? copy.machineOffline : copy.machineTimeout}
      </p>
    {/if}
  </div>
{/if}

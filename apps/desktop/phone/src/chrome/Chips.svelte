<script lang="ts">
  // The workspace filter (phone-sessions S8; artboard A1, A2, G1-G3): one row of
  // chips under the header, on the inbox AND on the history, because the two are
  // narrowed by the SAME choice - the inbox's four cards and the history's list
  // move together, and the history is asked of the server with the chip's opaque
  // id (never a path).
  //
  // Three rules of the artboard, and nothing of this component invents a fourth:
  //
  // - the first chip is the one that filters nothing (`Todos` / `All`);
  // - the row SCROLLS sideways instead of wrapping, so a thumb never finds a chip
  //   where it did not leave one, and the edge fades instead of cutting one off;
  // - a workspace whose chat needs the reader carries the dot, and the dot's
  //   meaning travels as text for a screen reader - never as a colour alone.
  import type { PhoneCopy } from '../copy'
  import type { Chip } from '../history'

  let {
    chips,
    filter,
    copy,
    onFilter,
  }: {
    /** The chips, already built and ordered (`history.chips`). */
    chips: Chip[]
    /** The chip that is on, `null` for the one that filters nothing. */
    filter: string | null
    copy: PhoneCopy
    onFilter: (id: string | null) => void
  } = $props()
</script>

<div class="pwa-chipwrap">
  <div class="pwa-chips" role="group" aria-label={copy.filterBy}>
    <button
      class="pwa-chip"
      type="button"
      aria-pressed={filter === null}
      onclick={() => onFilter(null)}
    >
      {copy.all}
    </button>
    {#each chips as chip (chip.id)}
      <button
        class="pwa-chip"
        type="button"
        aria-pressed={filter === chip.id}
        onclick={() => onFilter(chip.id)}
      >
        <span class="pwa-cl">{chip.label}</span>
        {#if chip.needsYou}
          <span class="pwa-cd" aria-hidden="true"></span>
          <span class="pwa-vh">{copy.needsYouHere(chip.label)}</span>
        {/if}
      </button>
    {/each}
  </div>
  <span class="pwa-fade" aria-hidden="true"></span>
</div>

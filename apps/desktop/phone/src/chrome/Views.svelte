<script lang="ts">
  // The chat's two views, Chat | Agentes (phone-access S5, artboard screens B and
  // C): the phone's version of the desktop panel's own choice, at the top of a
  // chat because the phone has no aside to put it in.
  //
  // A tablist, not two buttons: the selected view is `aria-selected` and the
  // arrow keys / Home / End walk it, exactly as the panel's rail does. Each tab
  // is at least 44px tall, which is the artboard's rule for every touch target.
  import type { PhoneCopy } from '../copy'

  let {
    view,
    agents,
    copy,
    onSelect,
  }: {
    /** The view drawn right now. */
    view: 'chat' | 'agents'
    /** How many agents this chat lists, drawn beside the word. */
    agents: number
    copy: PhoneCopy
    onSelect: (view: 'chat' | 'agents') => void
  } = $props()

  /** The two tabs, in the order they are drawn. */
  const TABS = ['chat', 'agents'] as const

  /** Walks the tablist with the keyboard, which is what `role=tab` promises. */
  function keydown(event: KeyboardEvent, index: number): void {
    const step = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0
    const target =
      event.key === 'Home'
        ? 0
        : event.key === 'End'
          ? TABS.length - 1
          : step === 0
            ? -1
            : (index + step + TABS.length) % TABS.length
    if (target < 0) return
    event.preventDefault()
    onSelect(TABS[target])
    const buttons = (event.currentTarget as HTMLElement | null)?.parentElement?.querySelectorAll(
      '[role="tab"]',
    )
    ;(buttons?.[target] as HTMLElement | undefined)?.focus()
  }
</script>

<div class="pwa-seg" role="tablist" aria-label={copy.views}>
  {#each TABS as tab, index (tab)}
    <button
      class="pwa-sg"
      type="button"
      role="tab"
      aria-selected={view === tab}
      tabindex={view === tab ? 0 : -1}
      onclick={() => onSelect(tab)}
      onkeydown={(event) => keydown(event, index)}
    >
      {tab === 'chat' ? copy.chat : copy.agents}
      {#if tab === 'agents' && agents > 0}
        <span class="pwa-n">{agents}</span>
      {/if}
    </button>
  {/each}
</div>

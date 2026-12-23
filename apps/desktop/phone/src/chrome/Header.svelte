<script lang="ts">
  // The phone's header (phone-access S5, artboard screens A-D): the arrow that
  // goes up ONE level, the title, the context line under it (a chat's workspace
  // and model - the phone has no sidebar to say where it is), and the live mark.
  //
  // The live mark is a dot and nothing else, and it exists ONLY while the stream
  // is open: the artboard's rule for the phone. When it is not, the band below the
  // header says so (chrome/Band.svelte), so the state is never carried by a colour
  // alone - the dot's own name travels for a screen reader either way. The inbox's
  // own chip says either state in words: En línea with a green dot while live, or
  // Reconectando with the warning dot while the stream is closed (phone-redesign
  // T2).
  import type { Snippet } from 'svelte'
  import type { PhoneCopy } from '../copy'
  import MachineSwitcher from './MachineSwitcher.svelte'

  let {
    title,
    subtitle = null,
    back = null,
    onBack = null,
    live = false,
    status = null,
    actions = undefined,
    copy,
  }: {
    /** The screen's own title: a chat's, an agent's, or the inbox's word. */
    title: string
    /** The line under it, already written (`format.contextLine`), never a `context`. */
    subtitle?: string | null
    /** The arrow's accessible name, `null` on the inbox (the top level). */
    back?: string | null
    onBack?: (() => void) | null
    /** Whether the stream is open right now. */
    live?: boolean
    /** The inbox's connection chip: a dot and one word, or `null`. */
    status?: string | null
    /** Optional trailing controls (the inbox's notification bell). */
    actions?: Snippet
    copy: PhoneCopy
  } = $props()

  // The chip has two states and each has its own word (phone-redesign T2): the
  // reconnecting label is the one that takes the warning dot.
  const reconnecting = $derived(status === copy.reconnectingChip)
</script>

<header class="pwa-top">
  {#if onBack !== null}
    <button class="pwa-back" type="button" aria-label={back ?? copy.backToChats} onclick={onBack}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M15 5l-7 7 7 7" />
      </svg>
    </button>
  {/if}
  <div class="pwa-hd">
    <h1 class="pwa-title" class:small={onBack !== null}>{title}</h1>
    {#if subtitle !== null && subtitle !== ''}
      <p class="pwa-ctx">{subtitle}</p>
    {/if}
  </div>
  <MachineSwitcher {copy} />
  {#if actions}
    {@render actions()}
  {/if}
  {#if live}
    <span class="pwa-live">
      <i aria-hidden="true"></i>
      <span class="pwa-vh">{copy.live}</span>
    </span>
  {/if}
  {#if status !== null}
    <span class="pwa-online" class:reconnecting>
      <span class="pwa-online-dot" aria-hidden="true"></span>
      {status}
    </span>
  {/if}
</header>

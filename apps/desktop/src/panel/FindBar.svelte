<script lang="ts">
  // The in-file find bar (file-drawer-tabs T2): a query, previous/next
  // navigation, an honest match count or no-matches state, and close.
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { fileCopy } from './file-copy'

  let {
    query,
    active,
    count,
    onQuery,
    onNext,
    onPrev,
    onClose,
  }: {
    query: string
    /** The active match's 0-based index, or `-1` when there is none. */
    active: number
    count: number
    onQuery: (value: string) => void
    onNext: () => void
    onPrev: () => void
    onClose: () => void
  } = $props()

  const copy = $derived(fileCopy(language.current))
  let field = $state<HTMLInputElement | null>(null)

  $effect(() => {
    field?.focus()
    field?.select()
  })

  function keyed(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      onClose()
      return
    }
    if (event.key === 'Enter') {
      event.preventDefault()
      if (count > 0) {
        if (event.shiftKey) onPrev()
        else onNext()
      }
    }
  }
</script>

<div class="fd-find" role="search">
  <input
    bind:this={field}
    type="text"
    role="searchbox"
    aria-label={copy.findInFile}
    placeholder={copy.findPlaceholder}
    value={query}
    oninput={(event) => onQuery((event.currentTarget as HTMLInputElement).value)}
    onkeydown={keyed}
    spellcheck="false"
    autocomplete="off"
  />
  {#if query !== ''}
    <span class="fd-find-count" class:none={count === 0} role="status">
      {count === 0 ? copy.noMatches : copy.matchCount(active < 0 ? 1 : active + 1, count)}
    </span>
  {/if}
  <button
    type="button"
    class="ic fd-find-btn fd-find-prev"
    aria-label={copy.findPrevious}
    title={copy.findPrevious}
    disabled={count === 0}
    onclick={onPrev}
  >
    <Icon name="chevronDown" size={14} />
  </button>
  <button
    type="button"
    class="ic fd-find-btn"
    aria-label={copy.findNext}
    title={copy.findNext}
    disabled={count === 0}
    onclick={onNext}
  >
    <Icon name="chevronDown" size={14} />
  </button>
  <button
    type="button"
    class="ic fd-find-btn"
    aria-label={copy.closeFind}
    title={copy.closeFind}
    onclick={onClose}
  >
    <Icon name="x" size={14} />
  </button>
</div>

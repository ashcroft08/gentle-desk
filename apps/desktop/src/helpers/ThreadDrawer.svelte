<script lang="ts">
  // An agent's thread in its own lateral drawer (modals-views T1, S2): a side
  // column beside the chat, NOT a modal, so the chat and its composer stay
  // visible and usable while the live thread is read. It has its own header
  // (title and close control) and its own scroll height-bounded by the app
  // frame; the shell owns Escape and returns the focus to the opener.
  import type { HelperThreadView as HelperThreadModel } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import HelperThread from './HelperThread.svelte'
  import { helpersCopy } from './copy'

  let {
    thread,
    startedAt = null,
    onStop,
    onClose,
  }: {
    /** The selected helper's thread, as Rust pushed it. */
    thread: HelperThreadModel
    /** The child's own start of this agent, the card's own clock. */
    startedAt?: number | null
    /** Stop this helper: the shell sends StopHelper with the thread's own id. */
    onStop: (id: string) => void
    /** Close the drawer: the shell sends CloseHelper and restores focus. */
    onClose: () => void
  } = $props()

  const copy = $derived(helpersCopy(language.current))
</script>

<aside class="thread-drawer" aria-label={copy.threadLabel}>
  <header class="td-head">
    <h2 class="td-title">{copy.threadLabel}</h2>
    <button
      type="button"
      class="ic td-close"
      aria-label={copy.closeThread}
      title={copy.closeThread}
      onclick={onClose}
    >
      <Icon name="x" size={16} />
    </button>
  </header>
  <div class="td-body">
    <HelperThread {thread} {startedAt} {onStop} />
  </div>
</aside>

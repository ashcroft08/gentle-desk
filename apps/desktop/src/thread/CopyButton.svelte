<script lang="ts">
  // The one action of the thread: copy the finished message's raw markdown, and say
  // whether it really got there.
  //
  // It is an ICON that only exists while the pointer is over the message (or the
  // button itself has focus): a word on every finished reply is furniture, and the
  // thread is where the reader looks. The word survives as the accessible name and
  // the tooltip, so nothing is lost to a keyboard or a screen reader.
  //
  // The copy itself is the page's own clipboard write, not the CopyMessage intent:
  // that intent hands the text to a thread of its own and only logs a refused write
  // (`apps/desktop/src-tauri/src/commands.rs:679`), while this button has to know the
  // result to say it. `MessageView.text` IS the string the intent would copy
  // (`apps/desktop/src-tauri/src/view.rs:139`), so the same bytes land.
  //
  // Once it copied, the icon becomes a check with the word beside it for about a
  // second and a half - in place, nothing covering the reply - and a refused copy
  // leaves the line that says so instead. The word is also what a screen reader
  // hears, through one polite live region of this control's own: it is drawn (empty)
  // as soon as the reply is, so the change of text is what a reader announces, and
  // the button's accessible name never moves under a reader's focus.
  import { onDestroy } from 'svelte'
  import { copyFeedbackCopy } from '../copy-feedback/copy'
  import { createCopyFeedback } from '../copy-feedback/feedback.svelte'
  import { language } from '../i18n/language.svelte'
  import { threadCopy } from './copy'
  import { copySaid } from './said.svelte'

  let {
    /** The reply's own text: the raw markdown the shell holds, unchanged. */
    text,
  }: { text: string } = $props()

  /** Copy's word in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))
  const words = $derived(copyFeedbackCopy(language.current))

  const feedback = createCopyFeedback()
  const copied = $derived(feedback.state === 'copied')
  const failed = $derived(feedback.state === 'failed')
  /** What the live region beside the button says, from the one shared rule. */
  const spoken = $derived(copySaid(feedback.state, words))

  onDestroy(feedback.dispose)
</script>

<span class="vh" role="status" aria-live="polite">{spoken}</span>
<button
  class="copy"
  class:copy-said={spoken !== ''}
  class:copy-copied={copied}
  class:copy-failed={failed}
  type="button"
  aria-label={copy.copy}
  title={copy.copy}
  onclick={() => void feedback.run(text)}>
  {#if copied}
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12.5l5 5L20 6.5" /></svg>
    <span class="copy-word">{words.copied}</span>
  {:else}
    <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="9" y="9" width="11" height="11" rx="2" /><path d="M15 5.5H6.5A1.5 1.5 0 005 7v8.5" /></svg>
    {#if failed}<span class="copy-word">{words.failed}</span>{/if}
  {/if}
</button>

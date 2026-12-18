<script lang="ts">
  // An assistant message: its markdown, and Copy once it is finished. The
  // streaming case draws the body alone (crates/ui/src/view/thread.rs: no Copy
  // before `message_end`), and an errored message never reaches this component.
  // Copy is handed the message's own text, which is the exact string the shell
  // holds for it (`view.rs` copies `message.text`).
  import CopyButton from './CopyButton.svelte'
  import Markdown from './Markdown.svelte'

  let {
    text,
    html = '',
    copyable = false,
    folder = null,
  }: { text: string; html?: string; copyable?: boolean; folder?: string | null } = $props()
</script>

<Markdown {html} {folder} />
{#if copyable}
  <CopyButton {text} />
{/if}

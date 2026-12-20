<script lang="ts">
  // One item of a helper's thread, drawn the way the CHAT draws its own kind (S1):
  //
  // - Said: the helper's own words, as markdown through the thread's one
  //   renderer, so a link opens through `open_link` and a hostile payload is
  //   sanitized before it reaches the document;
  // - Thinking: the chat's reasoning row (`../thread/ReasoningRow.svelte`), with
  //   the item the contract carries - the helper publishes no stream and no
  //   clock, so the row folds and states no duration;
  // - Note: plain muted text, never markdown;
  // - Tool: the chat's tool card (`../thread/ToolCard.svelte`), the same quiet
  //   card, its subject from the raw arguments and its body from the output.
  //
  // The chat's components are reused as they are: nothing here restates how a
  // thought or a call is drawn, and the payloads arrive already bounded by the
  // same limit the chat applies to its own.
  import type {
    HelperThreadItemView_Serialize as Item,
  } from '../contract/bindings'
  import Markdown from '../thread/Markdown.svelte'
  import ReasoningRow from '../thread/ReasoningRow.svelte'
  import ToolCard from '../thread/ToolCard.svelte'

  let {
    item,
    html = '',
  }: {
    item: Item
    /** The markdown html of a `Said` item; empty for every other kind. */
    html?: string
  } = $props()
</script>

{#if item.kind === 'Said'}
  <div class="said">
    <Markdown {html} />
  </div>
{:else if item.kind === 'Thinking'}
  <ReasoningRow {item} />
{:else if item.kind === 'Note'}
  <p class="note">{item.text}</p>
{:else}
  <ToolCard tool={item} />
{/if}

<style>
  p {
    margin: 0;
    padding: 0;
  }

  .note {
    margin: 0;
    padding: 6px 10px;
    border-left: 2px solid var(--border);
    border-radius: 0 8px 8px 0;
    background: var(--surface);
    color: var(--muted);
    font-size: 12px;
    line-height: 1.5;
    white-space: pre-wrap;
  }
</style>

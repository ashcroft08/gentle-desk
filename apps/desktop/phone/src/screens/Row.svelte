<script lang="ts">
  // One row of a chat's thread, drawn with the components the WINDOW draws it
  // with (phone-access S5, S4's rule that a row is the same row): the user's
  // message is plain text (`thread/UserMessage.svelte`), the assistant's is the
  // thread's own markdown renderer (`thread/Markdown.svelte`, fed by the desktop's
  // incremental cache in `../markdown.ts`), a reasoning block is the chat's
  // reasoning row and a tool call is the chat's tool card.
  //
  // Nothing here restates how a row looks. The only new thing is the bubble shape
  // the phone gives a user message - the desktop's `.msg.u` is a sidebar-window
  // rhythm - and it is a class of this build's own (`pwa-u`).
  import type { ChatItemView_Serialize as Item } from '../../../src/phone/contract'
  import Markdown from '../../../src/thread/Markdown.svelte'
  import ReasoningRow from '../../../src/thread/ReasoningRow.svelte'
  import ToolCard from '../../../src/thread/ToolCard.svelte'
  import UserMessage from '../../../src/thread/UserMessage.svelte'
  import { htmlOf } from '../markdown'

  let { item }: { item: Item } = $props()
</script>

{#if item.kind === 'Message'}
  {#if item.data.role === 'User'}
    <div class="pwa-u">
      <UserMessage text={item.data.text} images={item.data.images} />
    </div>
  {:else}
    <div class="pwa-a">
      <Markdown html={htmlOf(item.data.id, item.data.text)} />
    </div>
  {/if}
{:else if item.kind === 'Thinking'}
  <ReasoningRow item={item.data} />
{:else}
  <ToolCard tool={item.data} />
{/if}

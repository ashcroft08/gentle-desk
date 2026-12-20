<script lang="ts">
  // The drawn markdown of one reply: html already rendered by `markdown.ts` and
  // already sanitized by `sanitize.ts` (DOMPurify with the thread's allowlist),
  // so this component places it and routes a click on a link to the shell. A
  // d2 fence arrives as a marker between the html blocks; it is split out and
  // drawn by DiagramBlock (odd/tasks/diagram-tool.md, T2).
  import DiagramBlock from '../diagrams/DiagramBlock.svelte'
  import { splitMarkdown } from '../diagrams/marker'
  import { linkClickHandler } from './links'

  let {
    html = '',
    folder = null,
    onOpenFile = null,
  }: {
    html?: string
    /** The foreground chat's folder, against which relative paths resolve. */
    folder?: string | null
    onOpenFile?: ((path: string) => void) | null
  } = $props()

  const parts = $derived(splitMarkdown(html))
</script>

<!-- A click or a middle click on a link is cancelled here and forwarded to
     `open_link` (web links) or `open_path` (local paths); a drawn reply never
     navigates the view. -->
<div
  class="md"
  onclick={(event) => linkClickHandler(event, folder, onOpenFile)}
  onauxclick={(event) => linkClickHandler(event, folder, onOpenFile)}
  role="presentation"
>
  {#each parts as part (part.key)}
    {#if part.kind === 'html'}
      <!-- Every html part is DOMPurify output from sanitize.ts, which drops
           script, style, iframe, form, img and every attribute but a link's href. -->
      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
      {@html part.html}
    {:else}
      <DiagramBlock source={part.source} />
    {/if}
  {/each}
</div>

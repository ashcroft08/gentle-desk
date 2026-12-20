<script lang="ts">
  // The drawn markdown of one reply: html already rendered by `markdown.ts` and
  // already sanitized by `sanitize.ts` (DOMPurify with the thread's allowlist),
  // so this component places it and routes a click on a link to the shell. A
  // d2 fence arrives as a marker between the html blocks; it is split out and
  // drawn by DiagramBlock (odd/tasks/diagram-tool.md, T2).
  import { untrack } from 'svelte'
  import DiagramBlock from '../diagrams/DiagramBlock.svelte'
  import CodeBlock from './CodeBlock.svelte'
  import { splitReply } from './code-block'
  import { filterWorkspaceFileLinks } from './file-links'
  import { linkClickHandler } from './links'
  import { workspaceFileIndex } from './workspace-files'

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

  /** The open folder's file index; `null` until it resolves or when unreadable. */
  let files = $state<ReadonlySet<string> | null>(null)
  let loadSeq = 0

  $effect(() => {
    const dir = folder
    const token = untrack(() => {
      loadSeq += 1
      return loadSeq
    })
    files = null
    if (dir === null || dir === '') return
    void workspaceFileIndex(dir).then((loaded) => {
      if (token === loadSeq) files = loaded
    })
    return () => {
      if (token === loadSeq) loadSeq += 1
    }
  })

  const parts = $derived(
    splitReply(html).map((part) =>
      part.kind === 'html'
        ? {
            ...part,
            html: filterWorkspaceFileLinks(part.html, folder, files, onOpenFile !== null),
          }
        : part,
    ),
  )
</script>

<!-- A click or a middle click on a link is cancelled here and forwarded to
     `open_link` (web links) or the drawer opener (existing workspace files); a
     drawn reply never navigates the view. -->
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
    {:else if part.kind === 'd2'}
      <DiagramBlock source={part.source} />
    {:else}
      <CodeBlock code={part.code} lang={part.lang} />
    {/if}
  {/each}
</div>

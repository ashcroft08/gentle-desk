<script lang="ts">
  // One file, READ-ONLY (pwa-parity S10): fetches GET api/file once for the
  // chosen relative path, then draws markdown with the thread's own renderer or
  // plain text with line numbers. Binary and truncated answers are said plainly;
  // there is no editor, no save and no write action on this screen.
  import { onDestroy } from 'svelte'
  import type { WorkspaceFileView } from '../../../src/phone/contract'
  import Markdown from '../../../src/thread/Markdown.svelte'
  import { fileUrl } from '../api'
  import { asFile, type Read, type ReadFailure } from '../read'
  import type { FilesCopy } from './copy'
  import { fileLines, isMarkdown } from './logic'
  import { fileHtmlOf } from './markdown'

  let {
    workspace,
    path,
    line = null,
    copy,
    read,
    onBack,
  }: {
    workspace: string
    path: string
    line?: number | null
    copy: FilesCopy
    read: Read<unknown>
    onBack: () => void
  } = $props()

  let file = $state<WorkspaceFileView | null>(null)
  let failure = $state<ReadFailure | null>(null)
  let loading = $state(true)
  let seq = 0

  async function ask(base: string, filePath: string, mine: number): Promise<void> {
    loading = true
    failure = null
    file = null
    const answer = asFile(await read(fileUrl(base, filePath)))
    if (mine !== seq) return
    loading = false
    if (!answer.ok) {
      failure = answer.failure
      return
    }
    file = answer.data
  }

  $effect(() => {
    const base = workspace
    const filePath = path
    void ask(base, filePath, ++seq)
  })

  onDestroy(() => {
    seq += 1
  })

  const lines = $derived(file !== null && !file.binary ? fileLines(file.content) : [])
  const markdown = $derived(
    file !== null && !file.binary && isMarkdown(path) ? fileHtmlOf(path, file.content) : '',
  )
</script>

<div class="pwa-files">
  <div class="pwa-file-head">
    <button class="pwa-back" type="button" aria-label={copy.backToFiles} onclick={onBack}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M15 5l-7 7 7 7" />
      </svg>
    </button>
    <h2 class="pwa-file-path">{path}</h2>
  </div>

  {#if loading}
    <p class="pwa-load-status" role="status">
      <span class="pwa-spin" aria-hidden="true"></span>
      <span>{copy.fileLoading}</span>
    </p>
  {:else if failure !== null}
    <p class="pwa-note-warn" role="alert">{copy.fileErrors[failure]}</p>
    <button
      class="pwa-act pwa-ghost"
      type="button"
      onclick={() => void ask(workspace, path, ++seq)}
    >
      {copy.retry}
    </button>
  {:else if file !== null}
    {#if file.truncated}
      <p class="pwa-files-note">{copy.fileTruncated}</p>
    {/if}
    {#if file.binary}
      <p class="pwa-empty">{copy.binary}</p>
    {:else if isMarkdown(path)}
      <div class="pwa-file-md">
        <Markdown html={markdown} />
      </div>
    {:else}
      <div class="pwa-code" role="region" aria-label={path}>
        {#each lines as text, index (index)}
          <div class="pwa-code-row" class:pwa-code-row-hit={line === index + 1}>
            <span class="pwa-code-n" aria-hidden="true">{index + 1}</span>
            <span class="pwa-code-l">{text}</span>
          </div>
        {/each}
      </div>
    {/if}
  {/if}
</div>

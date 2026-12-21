<script lang="ts">
  // The new-chat sheet's "Use an existing folder" face (pwa-parity S10): browses
  // the child folders of a base folder (the chosen workspace or Home) with
  // GET api/folders, moving only by relative names and the server's own parent.
  // Nothing is typed by hand: "Use this folder" hands the relative path back to
  // the sheet, which adopts it through POST api/workspace/adopt.
  import { onDestroy } from 'svelte'
  import type { PhoneFoldersView_Serialize as FoldersView } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import { foldersUrl } from '../api'
  import { asFolders, type Read } from '../read'
  import type { NewChatCopy } from './copy'

  let {
    copy,
    workspace,
    baseLabel,
    read,
    act = perform,
    onAdopted,
    onCancel,
  }: {
    copy: NewChatCopy
    /** The chosen workspace's opaque id, or null for the home folder. */
    workspace: string | null
    /** The label of that base folder: the chosen workspace or Home. */
    baseLabel: string
    read: Read<unknown>
    act?: Act
    onAdopted: (workspace: { id: string; label: string }) => void
    onCancel: () => void
  } = $props()

  let view = $state<FoldersView | null>(null)
  let path = $state('')
  let loading = $state(true)
  let readFailed = $state(false)
  let busy = $state(false)
  let failure = $state<Failure | null>(null)
  let seq = 0

  async function ask(base: string | null, rel: string, mine: number): Promise<void> {
    loading = true
    readFailed = false
    view = null
    const answer = asFolders(await read(foldersUrl({ workspace: base, path: rel })))
    if (mine !== seq) return
    loading = false
    if (!answer.ok) {
      readFailed = true
      return
    }
    view = answer.data
    path = answer.data.path
  }

  $effect(() => {
    const base = workspace
    const mine = ++seq
    path = ''
    view = null
    readFailed = false
    void ask(base, '', mine)
  })

  onDestroy(() => {
    seq += 1
  })

  const shownPath = $derived(path === '' ? baseLabel : `${baseLabel}/${path}`)

  function open(rel: string): void {
    if (busy || loading) return
    path = rel
    void ask(workspace, rel, ++seq)
  }

  function enter(name: string): void {
    if (view === null) return
    open(view.path === '' ? name : `${view.path}/${name}`)
  }

  function retry(): void {
    if (busy) return
    void ask(workspace, path, ++seq)
  }

  async function adopt(): Promise<void> {
    if (busy || loading || view === null) return
    busy = true
    failure = null
    const outcome = await act({ kind: 'workspaceAdopt', workspace, path: view.path })
    busy = false
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    const adopted = outcome.workspace
    if (adopted === undefined) {
      failure = 'refused'
      return
    }
    onAdopted(adopted)
  }
</script>

<div class="pwa-adopt">
  <div class="pwa-lbl">{copy.adoptCurrent}</div>
  <p class="pwa-sheet-p pwa-adopt-path">{shownPath}</p>

  {#if loading}
    <p class="pwa-sheet-p" role="status">{copy.loading}</p>
  {:else if readFailed}
    <p class="pwa-note-warn" role="alert">{copy.adoptLoadFailed}</p>
    <button class="pwa-act pwa-ghost" type="button" disabled={busy} onclick={retry}>
      {copy.retry}
    </button>
  {:else if view !== null}
    {#if view.parent !== null}
      <button
        class="pwa-act pwa-ghost"
        type="button"
        disabled={busy}
        onclick={() => open(view?.parent ?? '')}
      >
        {copy.adoptUp}
      </button>
    {/if}
    {#if view.folders.length === 0}
      <p class="pwa-sheet-p">{copy.adoptEmpty}</p>
    {:else}
      <div class="pwa-wslist" role="group" aria-label={copy.adoptList}>
        {#each view.folders as folder (folder)}
          <button
            class="pwa-ws-row"
            type="button"
            disabled={busy}
            onclick={() => enter(folder)}
          >
            <span class="pwa-ws-label">{folder}</span>
          </button>
        {/each}
      </div>
      {#if view.truncated}
        <p class="pwa-note">{copy.adoptTruncated}</p>
      {/if}
    {/if}
  {/if}

  {#if failure !== null}
    <p class="pwa-note-warn" role="alert">{copy.refusals[failure]}</p>
  {/if}

  <button
    class="pwa-opt pwa-pri"
    type="button"
    disabled={busy || loading || view === null}
    onclick={() => void adopt()}
  >
    {busy ? copy.adoptUsing : copy.adoptUse}
  </button>
  <button class="pwa-opt" type="button" disabled={busy} onclick={onCancel}>
    {copy.cancel}
  </button>
</div>

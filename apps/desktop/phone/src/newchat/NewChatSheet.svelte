<script lang="ts">
  // The new-chat sheet (phone-new-chat S1, T3; phone-polish S7; pwa-parity S5):
  // choose one of the workspaces the app already knows - never a path - write
  // the first message with the same composer the chat screen uses (clip, strip,
  // textarea, send, hint), attach validated images and documents, and start the
  // chat on the computer. One action at a time, the text and attachments stay on
  // every refusal, and the sheet lands on the new chat when the server answers.
  //
  // **New folder** creates a workspace from the phone: <parent>/<name> where the
  // parent is the chosen workspace (or the home folder when none is chosen, and
  // in the no-folders state), through the desktop's own create-folder rule. The
  // answer carries the new workspace's opaque id and label; the sheet selects it
  // and the normal Start the chat flow goes on in it. **Use an existing folder**
  // browses the same base's child folders by relative name and adopts the chosen
  // one through the desktop's own workspace rule.
  import { onDestroy, onMount } from 'svelte'
  import type { LanguageView } from '../../../src/phone/contract'
  import { WORKSPACES_URL } from '../api'
  import { perform, type Act, type Failure } from '../act'
  import { attachmentCopy } from '../attachments/copy'
  import { createAttachments } from '../attachments/queue.svelte'
  import Sheet from '../chrome/Sheet.svelte'
  import { get, type Read } from '../read'
  import { newChatCopy } from './copy'
  import NewChatComposer from './NewChatComposer.svelte'
  import NewChatTune from './NewChatTune.svelte'
  import AdoptFace from './AdoptFace.svelte'
  import NewFolderFace from './NewFolderFace.svelte'
  import WorkspacePicker from './WorkspacePicker.svelte'
  import type { CatalogModel } from '../composer/catalog'
  import {
    mergeWorkspace,
    preselect,
    readLastWorkspace,
    rememberWorkspace,
    workspacesViewOf,
    type KnownWorkspace,
  } from './workspaces'

  let {
    language,
    filter = null,
    act = perform,
    read = get,
    returnFocus = null,
    onClose,
    onDone,
  }: {
    language: LanguageView
    /** The chip that is filtering Chats, preselected when it is a known workspace. */
    filter?: string | null
    act?: Act
    read?: Read<unknown>
    returnFocus?: HTMLElement | null
    onClose: () => void
    onDone: (chat: string) => void
  } = $props()

  const copy = $derived(newChatCopy(language))
  const attachCopy = $derived(attachmentCopy(language))
  const attachments = createAttachments({ deferred: true })
  onDestroy(() => attachments.dispose())
  let workspaces = $state<KnownWorkspace[] | null>(null)
  let readFailure = $state<Failure | null>(null)
  let selected = $state<string | null>(null)
  let draft = $state('')
  let busy = $state(false)
  let failure = $state<Failure | null>(null)
  /** Which face the sheet draws: the main chooser or one of its two folder faces. */
  let face = $state<'main' | 'create' | 'adopt'>('main')
  let createFailure = $state<Failure | null>(null)
  /** The model and effort the first message carries (pwa-parity S6), or null
   *  for the computer's own defaults. */
  let model = $state<CatalogModel | null>(null)
  let effort = $state<string | null>(null)

  const chosen = $derived(workspaces?.find((workspace) => workspace.id === selected) ?? null)
  const canSend = $derived(
    draft.trim() !== '' && !busy && selected !== null && attachments.ready,
  )

  function choose(id: string): void {
    selected = id
  }

  async function load(): Promise<void> {
    const answer = await read(WORKSPACES_URL)
    const view = answer.ok ? workspacesViewOf(answer.data) : null
    if (view === null) {
      readFailure = !answer.ok && answer.failure === 'network' ? 'network' : 'unavailable'
      return
    }
    workspaces = view.workspaces
    selected = preselect(view.workspaces, filter, readLastWorkspace())
  }

  onMount(() => void load())

  function close(): void {
    if (!busy) onClose()
  }

  /** Selects a workspace the server made or adopted, replacing its row if known. */
  function selectWorkspace(workspace: KnownWorkspace): void {
    workspaces = mergeWorkspace(workspaces, workspace)
    selected = workspace.id
    rememberWorkspace(workspace.id)
  }

  /** Opens the create-folder face: the chosen workspace (or Home) is the parent. */
  function openCreate(): void {
    createFailure = null
    face = 'create'
  }

  /** Creates the workspace on the computer and selects it in the sheet. */
  async function createFolder(wanted: string): Promise<void> {
    if (wanted === '' || busy) return
    busy = true
    createFailure = null
    const outcome = await act({ kind: 'workspaceCreate', workspace: selected, name: wanted })
    busy = false
    if (!outcome.ok) {
      createFailure = outcome.failure
      return
    }
    const created = outcome.workspace
    if (created === undefined) {
      createFailure = 'refused'
      return
    }
    selectWorkspace(created)
    face = 'main'
  }

  async function send(): Promise<void> {
    const text = draft.trim()
    if (text === '' || busy || selected === null || !attachments.ready) return
    busy = true
    failure = null
    const ready = attachments.items.length > 0 ? await attachments.payloads() : []
    if (ready === null) {
      busy = false
      failure = 'refused'
      return
    }
    const outcome = await act({
      kind: 'new',
      workspace: selected,
      text,
      ...(ready.length > 0 ? { attachments: ready } : {}),
      ...(model !== null ? { model: { provider: model.provider, model_id: model.model_id } } : {}),
      ...(effort !== null ? { effort } : {}),
    })
    busy = false
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    if (outcome.chat === undefined || outcome.chat === '') {
      failure = 'refused'
      return
    }
    rememberWorkspace(selected)
    attachments.clear()
    onDone(outcome.chat)
  }
</script>

<Sheet labelledby="pwa-newchat-title" {returnFocus} onClose={close}>
  <h2 class="pwa-sheet-t" id="pwa-newchat-title">
    {face === 'create' ? copy.newFolderTitle : face === 'adopt' ? copy.adoptTitle : copy.title}
  </h2>
  {#if face === 'create'}
    <NewFolderFace
      {copy}
      parent={chosen?.label ?? copy.parentHome}
      {busy}
      failure={createFailure}
      onCreate={(name) => void createFolder(name)}
      onCancel={() => (face = 'main')}
    />
  {:else if face === 'adopt'}
    <AdoptFace
      {copy}
      workspace={selected}
      baseLabel={chosen?.label ?? copy.parentHome}
      {read}
      {act}
      onAdopted={(adopted) => {
        selectWorkspace(adopted)
        face = 'main'
      }}
      onCancel={() => (face = 'main')}
    />
  {:else if workspaces === null && readFailure === null}
    <p class="pwa-sheet-p" role="status">{copy.loading}</p>
  {:else if readFailure !== null}
    <p class="pwa-note-warn" role="alert">{copy.refusals[readFailure]}</p>
    <button class="pwa-act pwa-ghost" type="button" onclick={close}>{copy.understand}</button>
  {:else if workspaces !== null && workspaces.length === 0}
    <p class="pwa-sheet-p">{copy.noWorkspaces}</p>
    <button class="pwa-act pwa-ghost" type="button" disabled={busy} onclick={openCreate}>
      {copy.newFolder}
    </button>
    <button class="pwa-act pwa-ghost" type="button" disabled={busy} onclick={() => (face = 'adopt')}>
      {copy.adoptExisting}
    </button>
    <button class="pwa-act pwa-ghost" type="button" onclick={close}>{copy.understand}</button>
  {:else if workspaces !== null}
    <div class="pwa-lbl">{copy.workspace}</div>
    <WorkspacePicker {copy} {workspaces} {selected} disabled={busy} onChoose={choose} />
    <button class="pwa-act pwa-ghost" type="button" disabled={busy} onclick={openCreate}>
      {copy.newFolder}
    </button>
    <button class="pwa-act pwa-ghost" type="button" disabled={busy} onclick={() => (face = 'adopt')}>
      {copy.adoptExisting}
    </button>
    <NewChatTune {language} {read} bind:model bind:effort />
    <NewChatComposer
      {copy}
      {attachCopy}
      {attachments}
      bind:draft
      {busy}
      {failure}
      canSend={canSend && !busy}
      onSend={() => void send()}
    />
  {/if}
</Sheet>

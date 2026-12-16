<script lang="ts">
  // The new-chat sheet (phone-new-chat S1, T3; phone-polish S7): choose one of
  // the workspaces the app already knows - never a path - write the first message
  // with the same composer the chat screen uses (clip, strip, textarea, send,
  // hint), attach validated images and documents, and start the chat on the
  // computer. One action at a time, the text and attachments stay on every
  // refusal, and the sheet lands on the new chat when the server answers.
  import { onDestroy, onMount } from 'svelte'
  import type { LanguageView } from '../../../src/phone/contract'
  import Icon from '../../../src/icons/Icon.svelte'
  import { WORKSPACES_URL } from '../api'
  import { perform, type Act, type Failure } from '../act'
  import { attachmentCopy } from '../attachments/copy'
  import { createAttachments } from '../attachments/queue.svelte'
  import Sheet from '../chrome/Sheet.svelte'
  import { get, type Read } from '../read'
  import { newChatCopy } from './copy'
  import NewChatComposer from './NewChatComposer.svelte'
  import {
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
  let pickerOpen = $state(false)
  let query = $state('')

  const chosen = $derived(workspaces?.find((workspace) => workspace.id === selected) ?? null)
  const shown = $derived.by(() => {
    if (workspaces === null) return []
    const needle = query.trim().toLowerCase()
    if (needle === '') return workspaces
    return workspaces.filter((workspace) => workspace.label.toLowerCase().includes(needle))
  })
  const canSend = $derived(
    draft.trim() !== '' && !busy && selected !== null && attachments.ready,
  )

  function choose(id: string): void {
    selected = id
    pickerOpen = false
    query = ''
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
  <h2 class="pwa-sheet-t" id="pwa-newchat-title">{copy.title}</h2>
  {#if workspaces === null && readFailure === null}
    <p class="pwa-sheet-p" role="status">{copy.loading}</p>
  {:else if readFailure !== null}
    <p class="pwa-note-warn" role="alert">{copy.refusals[readFailure]}</p>
    <button class="pwa-act pwa-ghost" type="button" onclick={close}>{copy.understand}</button>
  {:else if workspaces !== null && workspaces.length === 0}
    <p class="pwa-sheet-p">{copy.noWorkspaces}</p>
    <button class="pwa-act pwa-ghost" type="button" onclick={close}>{copy.understand}</button>
  {:else if workspaces !== null}
    <div class="pwa-lbl">{copy.workspace}</div>
    <button
      class="pwa-wsbtn"
      type="button"
      aria-label={`${copy.workspace}: ${chosen?.label ?? ''}`}
      aria-expanded={pickerOpen}
      aria-controls="pwa-ws-picker"
      disabled={busy}
      onclick={() => (pickerOpen = !pickerOpen)}
    >
      <span class="pwa-wsbtn-main">
        <Icon name="folder" size={18} />
        <span class="pwa-wsbtn-label">{chosen?.label ?? ''}</span>
      </span>
      <span class="pwa-wschev" aria-hidden="true"><Icon name="chevronDown" size={20} /></span>
    </button>
    {#if pickerOpen}
      <div class="pwa-picker" id="pwa-ws-picker">
        <div class="pwa-searchwrap">
          <Icon name="search" size={16} />
          <input
            class="pwa-search"
            type="search"
            placeholder={copy.searchWorkspace}
            aria-label={copy.searchWorkspace}
            bind:value={query}
          />
        </div>
        <div class="pwa-wslist" role="radiogroup" aria-label={copy.workspace}>
          {#each shown as workspace (workspace.id)}
            <button
              class="pwa-ws-row"
              type="button"
              role="radio"
              aria-checked={selected === workspace.id}
              disabled={busy}
              onclick={() => choose(workspace.id)}
            >
              <span class="pwa-ws-label">{workspace.label}</span>
              {#if selected === workspace.id}
                <span class="pwa-check" aria-hidden="true"><Icon name="check" size={18} /></span>
              {/if}
            </button>
          {/each}
        </div>
      </div>
    {/if}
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

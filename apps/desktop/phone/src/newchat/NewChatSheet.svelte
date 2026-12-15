<script lang="ts">
  // The new-chat sheet (phone-new-chat S1, T3; artboard states B-F): choose one of
  // the workspaces the app already knows - never a path - write the first message
  // and start the chat on the computer. One action at a time, the text stays on
  // every refusal, and the sheet lands on the new chat when the server answers.
  import { onMount } from 'svelte'
  import type { LanguageView } from '../../../src/phone/contract'
  import { WORKSPACES_URL } from '../api'
  import { perform, type Act, type Failure } from '../act'
  import Sheet from '../chrome/Sheet.svelte'
  import { shouldSend } from '../../../src/composer/keys'
  import { get, type Read } from '../read'
  import { newChatCopy } from './copy'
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
  let workspaces = $state<KnownWorkspace[] | null>(null)
  let readFailure = $state<Failure | null>(null)
  let selected = $state<string | null>(null)
  let draft = $state('')
  let busy = $state(false)
  let failure = $state<Failure | null>(null)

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
    if (text === '' || busy || selected === null) return
    busy = true
    failure = null
    const outcome = await act({ kind: 'new', workspace: selected, text })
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
    onDone(outcome.chat)
  }

  function keyed(event: KeyboardEvent): void {
    if (!shouldSend(event)) return
    event.preventDefault()
    void send()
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
    <div class="pwa-lbl">{copy.folder}</div>
    <div class="pwa-wslist" role="radiogroup" aria-label={copy.folder}>
      {#each workspaces as workspace (workspace.id)}
        <button
          class="pwa-ws-row"
          type="button"
          role="radio"
          aria-checked={selected === workspace.id}
          disabled={busy}
          onclick={() => (selected = workspace.id)}
        >
          <span class="pwa-radio" aria-hidden="true"></span>
          <span class="pwa-ws-label">{workspace.label}</span>
        </button>
      {/each}
    </div>
    <div class="pwa-lbl">{copy.firstMessage}</div>
    <div class="pwa-entry">
      <textarea
        class="pwa-ta"
        rows="2"
        aria-label={copy.firstMessage}
        placeholder={copy.placeholder}
        disabled={busy}
        bind:value={draft}
        onkeydown={keyed}
      ></textarea>
      <button
        class="pwa-sendb"
        type="button"
        aria-label={busy ? copy.openingLabel : failure !== null ? copy.retry : copy.start}
        disabled={busy || draft.trim() === ''}
        onclick={() => void send()}
      >
        {#if busy}
          <span class="pwa-spin" aria-hidden="true"></span>
        {:else}
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M5 12l7-7 7 7" /></svg>
        {/if}
      </button>
    </div>
    {#if failure !== null}
      <p class="pwa-note-warn" role="alert">{copy.refusals[failure]}</p>
    {:else}
      <p class="pwa-hint" role={busy ? 'status' : undefined}>
        {busy ? copy.opening : copy.hint}
      </p>
    {/if}
  {/if}
</Sheet>

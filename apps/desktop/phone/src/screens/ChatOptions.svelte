<script lang="ts">
  // The chat options sheet (phone-new-chat S5, T3; artboard states H-I; pwa-parity
  // S2): Abrir, Renombrar, Cerrar chat, Borrar chat, the chat's folder and quiet
  // time. An idle chat closes directly; a working chat or one with a pending
  // question asks first, and only the confirm sends force true. Rename writes the
  // name through the desktop sidebar's own rule, and delete removes the session
  // file after a confirm that names the chat: both say only what the server
  // answered.
  import type { LanguageView, PhoneChatView_Serialize as Chat } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import Sheet from '../chrome/Sheet.svelte'
  import { composerCopy } from '../composer/copy'
  import { optionsCopy } from '../options/copy'
  import { needsConfirm, optionsSub } from '../options/rules'

  let {
    chat,
    language,
    act = perform,
    onOpen,
    onClosed,
    onRenamed,
    onDeleted,
    onClose,
  }: {
    chat: Chat
    language: LanguageView
    act?: Act
    onOpen: (chat: Chat) => void
    onClosed: (chat: Chat) => void
    onRenamed: (chat: Chat) => void
    onDeleted: (chat: Chat) => void
    onClose: () => void
  } = $props()

  const copy = $derived(optionsCopy(language))
  const refusals = $derived(composerCopy(language).refusals)
  const sub = $derived(optionsSub(chat, language, copy))
  /** Which face of the sheet is drawn: the menu, or one of its three asks. */
  let mode = $state<'menu' | 'closing' | 'renaming' | 'deleting'>('menu')
  /** The name typed in the rename face, starting from the chat's own title. */
  let name = $state('')
  let busy = $state(false)
  let failure = $state<Failure | null>(null)
  let nameField = $state<HTMLInputElement | null>(null)

  // The field takes focus as the rename face opens: the phone's keyboard comes up.
  $effect(() => {
    if (mode === 'renaming' && nameField !== null) nameField.focus()
  })

  async function close(force: boolean): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const outcome = await act({ kind: 'close', chat: chat.id, force })
    busy = false
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    onClosed(chat)
  }

  function askClose(): void {
    if (busy) return
    failure = null
    if (needsConfirm(chat.mark)) {
      mode = 'closing'
      return
    }
    void close(false)
  }

  /** Opens the rename face with the chat's own title already in the field. */
  function askRename(): void {
    if (busy) return
    failure = null
    name = chat.title
    mode = 'renaming'
  }

  /** Saves the trimmed name: a blank one is never sent. */
  async function rename(): Promise<void> {
    const wanted = name.trim()
    if (busy || wanted === '') return
    busy = true
    failure = null
    const outcome = await act({ kind: 'chatRename', chat: chat.id, name: wanted })
    busy = false
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    onRenamed(chat)
  }

  /** Deleting always asks first: the session file does not come back. */
  async function remove(): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const outcome = await act({ kind: 'chatDelete', chat: chat.id })
    busy = false
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    onDeleted(chat)
  }

  function keyed(event: KeyboardEvent): void {
    if (event.key === 'Enter') {
      event.preventDefault()
      void rename()
    }
  }
</script>

{#if mode === 'closing'}
  <Sheet labelledby="pwa-close-title" onClose={onClose}>
    <h2 class="pwa-sheet-t" id="pwa-close-title">{copy.confirmTitle}</h2>
    <p class="pwa-sheet-p">{copy.confirmBody(chat.title)}</p>
    {#if failure !== null}
      <p class="pwa-note-warn" role="alert">{refusals[failure]}</p>
    {/if}
    <button
      class="pwa-opt pwa-dan"
      type="button"
      disabled={busy}
      onclick={() => void close(true)}
    >
      {copy.confirm}
    </button>
    <button class="pwa-opt" type="button" onclick={() => (mode = 'menu')}>
      {copy.cancel}
    </button>
  </Sheet>
{:else if mode === 'renaming'}
  <Sheet labelledby="pwa-rename-title" onClose={onClose}>
    <h2 class="pwa-sheet-t" id="pwa-rename-title">{copy.renameTitle}</h2>
    <input
      class="pwa-field"
      type="text"
      autocomplete="off"
      spellcheck="false"
      aria-label={copy.renameTitle}
      maxlength="200"
      disabled={busy}
      bind:this={nameField}
      bind:value={name}
      onkeydown={keyed}
    />
    {#if failure !== null}
      <p class="pwa-note-warn" role="alert">{refusals[failure]}</p>
    {/if}
    <div class="pwa-row">
      <button
        class="pwa-opt pwa-pri"
        type="button"
        disabled={busy || name.trim() === ''}
        onclick={() => void rename()}
      >
        {busy ? copy.saving : copy.save}
      </button>
      <button class="pwa-opt" type="button" disabled={busy} onclick={() => (mode = 'menu')}>
        {copy.cancel}
      </button>
    </div>
  </Sheet>
{:else if mode === 'deleting'}
  <Sheet labelledby="pwa-delete-title" onClose={onClose}>
    <h2 class="pwa-sheet-t" id="pwa-delete-title">{copy.deleteTitle}</h2>
    <p class="pwa-sheet-p">{copy.deleteBody(chat.title)}</p>
    {#if failure !== null}
      <p class="pwa-note-warn" role="alert">{refusals[failure]}</p>
    {/if}
    <button class="pwa-opt pwa-dan" type="button" disabled={busy} onclick={() => void remove()}>
      {copy.deleteConfirm}
    </button>
    <button class="pwa-opt" type="button" onclick={() => (mode = 'menu')}>
      {copy.cancel}
    </button>
  </Sheet>
{:else}
  <Sheet labelledby="pwa-options-title" onClose={onClose}>
    <div class="pwa-menu">
      <div class="pwa-menu-head">
        <h2 class="pwa-menu-t" id="pwa-options-title">{chat.title}</h2>
        {#if sub !== null}
          <div class="pwa-menu-s">{sub}</div>
        {/if}
      </div>
      <button class="pwa-opt" type="button" onclick={() => onOpen(chat)}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h16M14 6l6 6-6 6" /></svg>
        {copy.open}
      </button>
      <button class="pwa-opt" type="button" disabled={busy} onclick={askRename}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 20h4L18 10l-4-4L4 16zM14 4l4 4" /></svg>
        {copy.rename}
      </button>
      <button class="pwa-opt pwa-dan" type="button" disabled={busy} onclick={askClose}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
        {copy.close}
      </button>
      <button class="pwa-opt pwa-dan" type="button" disabled={busy} onclick={() => ((failure = null), (mode = 'deleting'))}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12" /></svg>
        {copy.delete}
      </button>
      {#if failure !== null}
        <p class="pwa-note-warn" role="alert">{refusals[failure]}</p>
      {/if}
      <p class="pwa-hint">{copy.closeNote}</p>
    </div>
  </Sheet>
{/if}

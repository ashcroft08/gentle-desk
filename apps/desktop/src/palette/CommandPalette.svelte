<script lang="ts">
  import { Dialog } from 'bits-ui'
  import { tick } from 'svelte'
  import { language } from '../i18n/language.svelte'
  import Icon from '../icons/Icon.svelte'
  import { buildPaletteActions } from './actions'
  import { paletteCopy } from './copy'
  import PaletteResults from './PaletteResults.svelte'
  import {
    buildPaletteResults,
    flattenGroups,
    selectionAfter,
    type PaletteActionId,
    type PaletteChatSource,
    type PaletteItem,
    type PaletteMode,
    type PaletteSources,
    type PaletteWorkspaceSource,
  } from './model'
  import { folderNameOf, readFiles, readSessions } from './sources'

  let {
    folder = null,
    hasChat = false,
    newChatPath = null,
    onChat = () => {},
    onWorkspace = () => {},
    onFile = () => {},
    onAction = () => {},
  }: {
    folder?: string | null
    hasChat?: boolean
    newChatPath?: string | null
    onChat?: (id: string) => void
    onWorkspace?: (path: string) => void
    onFile?: (path: string) => void
    onAction?: (id: PaletteActionId) => void
  } = $props()

  const copy = $derived(paletteCopy(language.current))
  let open = $state(false)
  let mode = $state<PaletteMode>('all')
  let query = $state('')
  let selected = $state(0)
  let chats = $state<PaletteChatSource[]>([])
  let workspaces = $state<PaletteWorkspaceSource[]>([])
  let files = $state<string[]>([])
  let loadingSessions = $state(false)
  let loadingFiles = $state(false)
  let theme = $state<string | undefined>(undefined)
  let inputEl = $state<HTMLInputElement | null>(null)
  let previousFocus: HTMLElement | null = null
  let loadSeq = 0

  const folderName = $derived(folderNameOf(folder))
  const placeholder = $derived(mode === 'files' ? copy.placeholderFiles(folderName) : copy.placeholderAll)
  const actions = $derived(buildPaletteActions({ copy, language: language.current, hasChat, newChatPath, theme }))
  const sources = $derived<PaletteSources>({ chats, workspaces, files, actions })
  const groups = $derived(buildPaletteResults(query, sources, mode))
  const flat = $derived(flattenGroups(groups))
  const loading = $derived(mode === 'files' ? loadingFiles : loadingSessions || loadingFiles)
  const activeIndex = $derived(Math.min(selected, Math.max(0, flat.length - 1)))
  const activeId = $derived(flat.length > 0 ? `palette-option-${activeIndex}` : undefined)

  async function reload(): Promise<void> {
    const seq = ++loadSeq
    loadingSessions = true
    loadingFiles = folder !== null
    const [sessionAnswer, fileAnswer] = await Promise.all([
      readSessions(),
      folder === null ? Promise.resolve<string[]>([]) : readFiles(folder),
    ])
    if (seq !== loadSeq) return
    chats = sessionAnswer.chats
    workspaces = sessionAnswer.workspaces
    files = fileAnswer
    loadingSessions = false
    loadingFiles = false
  }

  function openWith(next: PaletteMode): void {
    if (open) {
      mode = next
      selected = 0
      return
    }
    previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
    query = ''
    selected = 0
    mode = next
    theme = document.documentElement.dataset.theme
    open = true
    void reload()
  }

  function close(): void {
    if (!open) return
    open = false
    const target = previousFocus
    previousFocus = null
    void tick().then(() => {
      if (document.querySelector('[role="dialog"]:not(.palette), [role="alertdialog"]') !== null)
        return
      if (target?.isConnected) target.focus()
    })
  }

  function choose(item: PaletteItem): void {
    close()
    if (item.kind === 'chat' && item.chatId !== undefined) onChat(item.chatId)
    else if (item.kind === 'workspace' && item.workspacePath !== undefined)
      onWorkspace(item.workspacePath)
    else if (item.kind === 'file' && item.filePath !== undefined) onFile(item.filePath)
    else if (item.kind === 'action' && item.actionId !== undefined) onAction(item.actionId)
  }

  function globalKey(event: KeyboardEvent): void {
    if (event.isComposing || event.defaultPrevented) return
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return
    const key = event.key.toLowerCase()
    if (key !== 'k' && key !== 'p') return
    event.preventDefault()
    if (event.repeat) return
    openWith(key === 'p' ? 'files' : 'all')
  }

  function inputKey(event: KeyboardEvent): void {
    if (event.isComposing) return
    if (event.key === 'Escape') {
      event.preventDefault()
      close()
      return
    }
    if (event.key === 'Enter') {
      event.preventDefault()
      const item = flat[activeIndex]
      if (item !== undefined) choose(item)
      return
    }
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return
    const next = selectionAfter(event.key, activeIndex, flat.length)
    if (next !== null) {
      event.preventDefault()
      selected = next
    }
  }

  function closedFocus(event: Event): void {
    event.preventDefault()
  }

  $effect(() => {
    if (open) inputEl?.focus()
  })

  $effect(() => {
    if (!open || flat.length === 0) return
    document.getElementById(`palette-option-${activeIndex}`)?.scrollIntoView({ block: 'nearest' })
  })
</script>

<svelte:window onkeydown={globalKey} />

<Dialog.Root bind:open onOpenChange={(next) => { if (!next) close() }}>
  <Dialog.Portal>
    <Dialog.Overlay class="ovl palette-ovl" />
    <Dialog.Content
      class="dlg palette"
      interactOutsideBehavior="ignore"
      onOpenAutoFocus={(event) => event.preventDefault()}
      onCloseAutoFocus={closedFocus}
    >
      <Dialog.Title class="palette-sr">{mode === 'files' ? copy.quickOpenTitle : copy.title}</Dialog.Title>
      <Dialog.Description class="palette-sr">{copy.footerHint}</Dialog.Description>
      <div class="palette-head">
        <Icon name="search" size={16} />
        <input
          bind:this={inputEl}
          class="palette-input"
          type="text"
          role="combobox"
          aria-label={copy.inputLabel}
          aria-expanded={flat.length > 0}
          aria-controls={flat.length > 0 ? 'palette-listbox' : undefined}
          aria-autocomplete="list"
          aria-activedescendant={activeId}
          autocomplete="off"
          spellcheck="false"
          placeholder={placeholder}
          bind:value={query}
          oninput={() => (selected = 0)}
          onkeydown={inputKey}
        />
        <button type="button" class="palette-close" aria-label={copy.close} title={copy.close} onclick={close}>
          <Icon name="x" size={16} />
        </button>
      </div>
      <PaletteResults
        {copy}
        {groups}
        {flat}
        {activeIndex}
        {loading}
        {mode}
        {folder}
        {query}
        onChoose={choose}
        onHover={(index) => (selected = index)}
      />
      <div class="palette-foot">{copy.footerHint}</div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

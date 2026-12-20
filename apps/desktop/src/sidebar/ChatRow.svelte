<script lang="ts">
  // One chat row of a workspace: its title, how long ago it was last written,
  // and the mark its activity calls for (reusing `Mark`, so the state is always
  // a shape and a name, never colour alone). Selected means foreground.
  //
  // The row's own "..." menu (T2, S4) offers Rename, Copy file path, Close chat
  // and Delete. Rename turns the title into an input, like the states board's
  // inline rename: Enter commits, Escape cancels, and the typed name goes to Rust
  // as the rename command (the title the state carries moves on the next push,
  // when the session list reads the appended name back). Copy file path (removal
  // S3) puts the session file's own name on the clipboard, where it is asked for
  // instead of printed in the delete dialog, and says whether it landed the way
  // every other copy control in the app does: the item becomes "✓ Copied", the
  // menu stays open while the word is up, and it goes when the word does. Close
  // chat (0.1.14) stops the chat's child and takes it off the open set, leaving
  // its row and its file alone - it is the way out of the Updates pane's
  // chats-closed gate. Delete opens the sidebar's
  // confirm dialog (T3). The items stay enabled always, because only the chat's
  // WORKING state refuses them, and that refusal is the state's to say (one
  // sentence, shared by all of them).
  import { onDestroy } from 'svelte'
  import { DropdownMenu } from 'bits-ui'
  import Icon from '../icons/Icon.svelte'
  import Mark from '../icons/Mark.svelte'
  import { markLabelsCopy, type MarkKind } from '../icons/shapes'
  import { copyFeedbackCopy } from '../copy-feedback/copy'
  import { createCopyFeedback } from '../copy-feedback/feedback.svelte'
  import { language } from '../i18n/language.svelte'
  import type { ChatRow } from '../sessions/rows'
  import { copySaid } from '../thread/said.svelte'
  import { sidebarCopy } from './copy'

  let {
    row,
    index,
    workspaceKey = null,
    active = false,
    selected = false,
    mark = null,
    onOpen,
    onHover,
    onKeydown,
    onRename,
    onClose,
    onDelete,
  }: {
    row: ChatRow
    /** The row's place in the drawn page, the key the tree uses to activate it. */
    index: number
    /** The workspace this chat sits under, so hovering it reveals that icon. */
    workspaceKey?: string | null
    /** Whether this row holds the tree's one roving tab stop. */
    active?: boolean
    selected?: boolean
    mark?: MarkKind | null
    onOpen: (row: ChatRow) => void
    onHover: (key: string | null) => void
    /** The tree's own key handler: one roving tab stop, arrow keys, Enter, Space. */
    onKeydown: (event: KeyboardEvent) => void
    /** The name the user typed for this chat, once they pressed Enter. */
    onRename: (row: ChatRow, name: string) => void
    /** This chat's Close chat: stop its child and take it off the open set. */
    onClose: (row: ChatRow) => void
    /** This chat's Delete: the sidebar opens the confirm dialog that names it. */
    onDelete: (row: ChatRow) => void
  } = $props()

  /** Whether the title is an input right now. */
  let renaming = $state(false)
  /** What the input holds; the row's title until the user types. */
  let draft = $state('')
  /** The input, so starting a rename can focus it. */
  let field = $state<HTMLInputElement | null>(null)
  /** Whether the actions menu is open, so its button keeps the slot it holds. */
  let menuOpen = $state(false)

  /**
   * The row's own words, in the language this run is set to (0.2.0, S3/D4). The
   * title inside the actions name is Rust's and travels through untouched (D7);
   * the mark's name is this app's own word for the state, so it comes from the
   * mark dictionary of the same language.
   */
  const copy = $derived(sidebarCopy(language.current))
  const markLabels = $derived(markLabelsCopy(language.current))
  const actions = $derived(copy.chatActions(row.title))
  /** The copy's two words in the same language, from the one shared dictionary. */
  const words = $derived(copyFeedbackCopy(language.current))

  /**
   * What this row's copy item is saying. The timer is the shared feedback's (no
   * timer of this row's own), and `dispose` below drops it if the row goes while
   * the word is still up.
   */
  const feedback = createCopyFeedback()
  const copied = $derived(feedback.state === 'copied')
  const failed = $derived(feedback.state === 'failed')
  /** What the row's live region says, from the one shared rule. */
  const spoken = $derived(copySaid(feedback.state, words))

  /** Whether a word is up, so the menu it was chosen from is held open for it. */
  let wordUp = false

  /**
   * The menu stays up while its word does and goes when the word goes, so the
   * confirmation is never drawn behind a menu that already closed: the shared
   * feedback timer is what ends it. `wordUp` is a plain variable on purpose - it
   * only remembers that a copy raised a word, and tracking it would make this
   * effect read something it also writes.
   */
  $effect(() => {
    if (feedback.state !== 'idle') {
      wordUp = true
      return
    }
    if (!wordUp) return
    wordUp = false
    menuOpen = false
  })

  onDestroy(feedback.dispose)

  $effect(() => {
    if (renaming && field !== null) {
      field.focus()
      field.select()
    }
  })

  function startRename(): void {
    draft = row.title
    renaming = true
  }

  function cancel(): void {
    renaming = false
    draft = ''
  }

  function commit(): void {
    const name = draft.trim()
    renaming = false
    // An unchanged name would only add a line the file does not need. Anything
    // else goes to Rust, a blank name included: the reason it cannot be used is
    // the backend's to say, and it reaches the user as the session notice.
    if (name !== row.title) onRename(row, name)
  }

  /**
   * The input owns the keyboard while it is open: the tree's handler would
   * otherwise read the arrows as row moves and Enter as "open this chat".
   */
  function typing(event: KeyboardEvent): void {
    event.stopPropagation()
    if (event.key === 'Enter') {
      event.preventDefault()
      commit()
    } else if (event.key === 'Escape') {
      event.preventDefault()
      cancel()
    }
  }

  /**
   * This chat's session file, on the clipboard (removal S3): the internal name is
   * noise in the dialog, so it lives here instead. The write is the page's own,
   * through the shared feedback seam, because only that seam knows whether the
   * system took the text - and a copy button that cannot say so would be the only
   * silent one in the app (the thread's and the settings' both say the word).
   */
  async function copyPath(): Promise<void> {
    await feedback.run(row.id)
  }
</script>

<div class="frow chat-row" class:menu-open={menuOpen}>
  <div
    class="row chat"
    role="treeitem"
    aria-level="2"
    aria-selected={selected}
    tabindex={active ? 0 : -1}
    data-row={index}
    onmouseenter={() => onHover(workspaceKey)}
    onclick={() => onOpen(row)}
    onkeydown={onKeydown}
  >
    {#if renaming}
      <input
        class="rn"
        type="text"
        aria-label={copy.chatName}
        bind:value={draft}
        bind:this={field}
        onkeydown={typing}
        onclick={(event) => event.stopPropagation()}
        onblur={cancel}
      />
    {:else}
      <span class="t">{row.title}</span>
    {/if}
    <span class="ago">{row.modified_ago}</span>
    {#if mark !== null}
      <Mark kind={mark} label={markLabels[mark]} />
    {/if}
  </div>
  <DropdownMenu.Root bind:open={menuOpen}>
    <DropdownMenu.Trigger
      class="ic nc tip-side"
      aria-label={actions}
      data-tip={copy.chatActionsTip}
      tabindex={active ? 0 : -1}
    >
      <Icon name="more" size={16} />
    </DropdownMenu.Trigger>
    <DropdownMenu.Portal>
      <!-- The menu opens inside the sidebar and away from its edge: right-aligned
           to this button, pulled a little further in, and kept off the window by
           the collision padding. The card (padding, radius, shadow, item hit
           areas) is `.menu`'s, shared with the New workspace menu. -->
      <DropdownMenu.Content
        class="menu chat-menu"
        aria-label={actions}
        side="bottom"
        align="end"
        alignOffset={-10}
        sideOffset={6}
        collisionPadding={12}
      >
        <DropdownMenu.Item onSelect={startRename}>
          <span class="mi" aria-hidden="true"><Icon name="pencil" size={14} /></span>
          <span class="ml">{copy.rename}</span>
        </DropdownMenu.Item>
        <!-- The copy item becomes its own confirmation, in place: the select is
             prevented (the bits-ui way of keeping the menu open) so the word is
             never drawn behind a closed menu, and the menu goes when the word
             does. Its accessible name stays the action, so nothing moves under a
             reader's focus; the row's polite live region says the word instead. -->
        <DropdownMenu.Item
          aria-label={copy.copyPath}
          onSelect={(event) => {
            event.preventDefault()
            void copyPath()
          }}>
          {#if copied}<span class="mi ok" aria-hidden="true">✓</span>{' '}<span class="ml">{words.copied}</span>{:else}<span class="mi" aria-hidden="true"><Icon name="file" size={14} /></span><span class="ml">{failed ? words.failed : copy.copyPath}</span>{/if}
        </DropdownMenu.Item>
        <DropdownMenu.Item onSelect={() => onClose(row)}>
          <span class="mi" aria-hidden="true"><Icon name="x" size={14} /></span>
          <span class="ml">{copy.closeChat}</span>
        </DropdownMenu.Item>
        <DropdownMenu.Separator class="sep" />
        <DropdownMenu.Item class="d" onSelect={() => onDelete(row)}>
          <span class="mi" aria-hidden="true"><Icon name="trash" size={14} /></span>
          <span class="ml">{copy.deleteChat}</span>
        </DropdownMenu.Item>
      </DropdownMenu.Content>
    </DropdownMenu.Portal>
  </DropdownMenu.Root>
  <!-- A copy the user chose from this row is heard as well as seen: one polite
       live region beside the menu, drawn empty until it has a word to say. -->
  <span class="vh" role="status" aria-live="polite">{spoken}</span>
</div>

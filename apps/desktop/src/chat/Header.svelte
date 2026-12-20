<script lang="ts">
  // The chat header: the foreground chat's title, the pencil that renames it in
  // place and - since status-panel S11 - ICON BUTTONS ONLY, pinned to the right
  // edge (01a, chat-chrome-helpers S2, 02-header-icons.html). The title is drawn
  // whole and cut by CSS for the width it has, so whoever asks for it - a hover, a
  // screen reader - still reads the session's full name. The artboard's "..." menu
  // (Delete and the rest) is NOT drawn: those actions live on the row, which keeps
  // its own menu.
  //
  // The pencil opens the SAME inline rename the row's menu opens - the title
  // becomes a field holding it, Enter commits, Escape cancels, losing the focus
  // commits - and reports the committed name through `onRename`, which the shell
  // sends as the row's own rename intent. The house has no pencil glyph in
  // `icons/shapes.ts`, so the artboard's Lucide outline is inlined here.
  //
  // S11 drew the rest of the row; the view buttons moved to the right rail
  // (shell-rail-pickers-modal T5), leaving the sidebar toggle, the title and the
  // pencil. No shortcut and no footer hint anywhere (S9).
  //
  // The pencil needs a chat to rename: drawn before the foreground chat reached
  // the shell, there is none. It is then `aria-disabled` and described by the line
  // that says why, so it stays reachable by the keyboard and NOTHING is silently
  // dropped - the field never opens, so no typed name is committed into a void.
  import SidebarToggle from './SidebarToggle.svelte'
  import { language } from '../i18n/language.svelte'
  import { RENAME_WHY_ID, chatCopy } from './copy'

  let {
    title,
    collapsed = false,
    canRename = true,
    onToggleSidebar = () => {},
    onRename = () => {},
  }: {
    title: string
    /** Whether the sidebar is collapsed, for the toggle's `aria-expanded`. */
    collapsed?: boolean
    /** Whether there is a chat the pencil can rename (a header drawn before the
     * foreground chat arrives has none). */
    canRename?: boolean
    onToggleSidebar?: () => void
    /** The name the user typed for this chat, once the field commits. */
    onRename?: (name: string) => void
  } = $props()

  /** The header's own words in the language the app holds (S5). */
  const copy = $derived(chatCopy(language.current))

  /** Whether the title is a field right now. */
  let renaming = $state(false)
  /** What the field holds; the title until the user types. */
  let draft = $state('')
  /** The field, so opening a rename can focus it. */
  let field = $state<HTMLInputElement | null>(null)

  $effect(() => {
    if (renaming && field !== null) {
      field.focus()
      field.select()
    }
  })

  function startRename(): void {
    // No chat to rename: the pencil is `aria-disabled` and says why, so the click
    // does nothing and the field never opens (chat-chrome-helpers S2).
    if (!canRename) return
    draft = title
    renaming = true
  }

  function cancel(): void {
    renaming = false
    draft = ''
  }

  function commit(): void {
    // A field that already closed (Escape, or the commit itself) sends nothing:
    // the blur that follows a commit is not a second one.
    if (!renaming) return
    const name = draft.trim()
    renaming = false
    // An unchanged name would only add a line the file does not need. Anything
    // else goes through, a blank name included: the reason it cannot be used is
    // the backend's to say, exactly as the row's rename has it.
    if (name !== title) onRename(name)
  }

  /** The field owns the keyboard while it is open. */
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
</script>

<header class="mh" class:renaming>
  <SidebarToggle {collapsed} onToggle={onToggleSidebar} />
  {#if renaming}
    <input
      class="rn"
      type="text"
      aria-label={copy.chatName}
      bind:value={draft}
      bind:this={field}
      onkeydown={typing}
      onblur={commit}
    />
  {:else}
    <h1 title={title}>{title}</h1>
    <button
      type="button"
      class="ic rn-pencil"
      aria-label={copy.renameChat}
      aria-disabled={canRename ? undefined : 'true'}
      aria-describedby={canRename ? undefined : RENAME_WHY_ID}
      data-tip={copy.renameChat}
      onclick={startRename}
    >
      <!-- 01a's `i-pencil` outline, inlined because the house has no pencil. -->
      <svg class="pencil" viewBox="0 0 24 24" aria-hidden="true">
        <path
          d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"
        />
        <path d="m15 5 4 4" />
      </svg>
    </button>
    {#if !canRename}
      <!-- Why the pencil renames nothing, which is what the pencil is described
           by: the faded state is never the only signal. -->
      <p class="rn-why" id={RENAME_WHY_ID}>{copy.renameReason}</p>
    {/if}
  {/if}
  <span class="sp"></span>
</header>

<style>
  /* The pencil hides like the copy does: opacity 0 until the mouse crosses the
     header or the keyboard reaches it, so the title line reads clean and the
     affordance appears where the cursor is. While the rename field is open the
     pencil stays visible, and it never hides from focus. The selector names the
     pencil alone: the Perfil and panel icons are the header's controls and are
     drawn at rest, as 02-header-icons.html draws them (S11). */
  button.ic.rn-pencil {
    opacity: 0;
    transition: opacity 100ms ease;
  }

  .mh:hover button.ic.rn-pencil,
  button.ic.rn-pencil:focus-visible,
  .mh.renaming button.ic.rn-pencil {
    opacity: 1;
  }





  .pencil {
    display: block;
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* The reason the pencil cannot rename: one line, cut by CSS like the title. */
  .rn-why {
    flex: 0 1 auto;
    min-width: 0;
    margin: 0 8px;
    overflow: hidden;
    color: var(--muted);
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>

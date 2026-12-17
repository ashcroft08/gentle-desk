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
  // S11 drew the rest of the row: the sidebar toggle, the title, the Perfil button
  // (the person glyph that replaces the tablist's third tab), a hairline, and the
  // status panel's toggle. The Perfil button is `aria-pressed` while that view
  // replaces the chat and a second press - or Escape - comes back; the panel's
  // icon paints its column while the panel is drawn and carries the running
  // agents' count as its badge, in its name too, so the number is never read off a
  // picture. No shortcut and no footer hint anywhere (S9).
  //
  // The pencil needs a chat to rename: drawn before the foreground chat reached
  // the shell, there is none. It is then `aria-disabled` and described by the line
  // that says why, so it stays reachable by the keyboard and NOTHING is silently
  // dropped - the field never opens, so no typed name is committed into a void.
  import SidebarToggle from './SidebarToggle.svelte'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { RENAME_WHY_ID, chatCopy, panelToggleName } from './copy'

  let {
    title,
    running = 0,
    collapsed = false,
    canRename = true,
    panelOpen = false,
    profileOpen = false,
    usageOpen = false,
    onToggleSidebar = () => {},
    onRename = () => {},
    onTogglePanel = () => {},
    onToggleProfile = () => {},
    onToggleUsage = () => {},
  }: {
    title: string
    /** How many helpers run right now, for the panel toggle's badge (S11). */
    running?: number
    /** Whether the sidebar is collapsed, for the toggle's `aria-expanded`. */
    collapsed?: boolean
    /** Whether there is a chat the pencil can rename (a header drawn before the
     * foreground chat arrives has none). */
    canRename?: boolean
    /** Whether the status panel is drawn beside the chat, for the toggle's
     * `aria-pressed` and its two glyphs (status-panel S3). */
    panelOpen?: boolean
    /** Whether the profile view replaces the chat, for the Perfil button's
     * `aria-pressed` and the way-back tip it draws (status-panel S11). */
    profileOpen?: boolean
    /** Whether the usage view replaces the chat, for the Usage button's
     * `aria-pressed` and the way-back tip it draws (header-usage S1). */
    usageOpen?: boolean
    onToggleSidebar?: () => void
    /** The name the user typed for this chat, once the field commits. */
    onRename?: (name: string) => void
    /** The user asked for the status panel to open or close (S3). */
    onTogglePanel?: () => void
    /** The user asked for the profile view, or for the chat back (S11). */
    onToggleProfile?: () => void
    /** The user asked for the usage view, or for the chat back (S1). */
    onToggleUsage?: () => void
  } = $props()

  /** The header's own words in the language the app holds (S5). */
  const copy = $derived(chatCopy(language.current))

  /** The panel toggle's name and tip: the panel's word, then the count (S11). */
  const panelName = $derived(panelToggleName(copy, running))

  /** The Perfil button itself, so Escape can leave the focus on it (S11). */
  let profile = $state<HTMLButtonElement | null>(null)
  /** The Usage button itself, so Escape can leave the focus on it (S1). */
  let usage = $state<HTMLButtonElement | null>(null)

  /**
   * Escape returns to the chat while the profile or usage view is open
   * (status-panel S11; header-usage S1). Two keys keep their own meaning first:
   * an open dialog owns Escape (the views' dialogs and the extension request
   * close, the view stays), and the rename field stops the key before it ever
   * arrives here.
   */
  function escapeKey(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || (!profileOpen && !usageOpen)) return
    if (document.querySelector('[role="dialog"]') !== null) return
    event.preventDefault()
    if (usageOpen) {
      onToggleUsage()
      usage?.focus()
      return
    }
    onToggleProfile()
    profile?.focus()
  }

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

<svelte:window onkeydown={escapeKey} />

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
  <!-- The Usage button (header-usage S1): the quota view beside Perfil. -->
  <button
    type="button"
    class="ic"
    aria-label={copy.usageToggle}
    aria-pressed={usageOpen}
    data-tip={usageOpen ? copy.usageBack : copy.usageToggle}
    bind:this={usage}
    onclick={onToggleUsage}
  >
    <Icon name="gauge" size={18} />
  </button>
  <!-- The Perfil button (S11): the chat's profile in the chat's place. -->
  <button
    type="button"
    class="ic"
    aria-label={copy.profileToggle}
    aria-pressed={profileOpen}
    data-tip={profileOpen ? copy.profileBack : copy.profileToggle}
    bind:this={profile}
    onclick={onToggleProfile}
  >
    <Icon name="user" size={18} />
  </button>
  <span class="mh-sep" aria-hidden="true"></span>
  <button
    type="button"
    class="ic tip-r"
    aria-label={panelName}
    aria-pressed={panelOpen}
    data-tip={panelName}
    onclick={onTogglePanel}
  >
    <Icon name={panelOpen ? 'panel-right-filled' : 'panel-right'} size={18} />
    {#if running > 0}
      <span class="sp-count" aria-hidden="true">{running}</span>
    {/if}
  </button>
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

  /* The artboard's hairline between the Perfil button and the panel's (S11). */
  .mh-sep {
    flex: none;
    width: 1px;
    height: 18px;
    background: var(--border);
  }

  /* The running agents' badge (S11): the accent pill over the panel icon. */
  .sp-count {
    position: absolute;
    top: -4px;
    right: -5px;
    display: grid;
    place-items: center;
    min-width: 15px;
    height: 15px;
    padding: 0 4px;
    border-radius: 999px;
    background: var(--accent);
    color: var(--bg);
    font-size: 10px;
    font-weight: 700;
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

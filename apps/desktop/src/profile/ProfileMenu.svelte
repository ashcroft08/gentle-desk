<script lang="ts">
  // One profile's actions menu (profile-management T3, S5; T6a, L17, L22, L23,
  // L26, L27): the actions that APPLY to that profile and to no other.
  //
  // It is the app's own menu - bits-ui's DropdownMenu, so the trigger carries
  // `aria-haspopup`/`aria-expanded`, the items are menu items and the arrow keys,
  // Home, End and Escape behave as every other menu in the app does - drawn in a
  // card of its own (`pvmenu`, never app.css's global `.menu`).
  //
  // The items depend on the card, exactly as the maintainer's ruling asks (L27):
  // the card this chat already uses never offers "Use in this chat"; the card that
  // already is the default never offers "Use as default...". Rename, duplicate and
  // delete are always there. Every item carries its explanation as a tooltip on
  // that item, so nothing is printed under the menu (L26).
  //
  // BOTH apply items act on THIS card's profile, never on the one the chat happens
  // to use today (L17): `session` binds it to this chat, `default` is the full
  // global apply, which asks the owner's confirmation first (L22). The tab draws
  // that dialog itself (`ProfileConfirm`), so this menu only asks for it.
  import { DropdownMenu } from 'bits-ui'
  import { dispatchIntent } from '../bridge'
  import type {
    ChatProfileDefinitionView_Serialize as Definition,
    ChatProfileView_Serialize as ChatProfile,
  } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import type { ProfileCopy } from './copy'
  import ProfileDelete from './ProfileDelete.svelte'
  import ProfileDuplicate from './ProfileDuplicate.svelte'
  import ProfileRename from './ProfileRename.svelte'
  import ProfileTip from './ProfileTip.svelte'
  import { copyNameFor, defaultChoices, followsOf } from './manage'
  import { usedName } from './rules'
  import { applyWrite } from './write-intents'

  let {
    chatId = null,
    profile,
    view,
    copy,
    saving = false,
    applying = false,
    onApply,
  }: {
    /** The chat whose own child performs the writes, `null` while none is open. */
    chatId?: string | null
    /** The profile this menu belongs to, and the one its actions act on. */
    profile: Definition
    /** The whole view: the neighbours are read from ITS stores, never a guess. */
    view: ChatProfile
    /** The tab's own words, which carry the menu's and the dialogs' (T3). */
    copy: ProfileCopy
    /** A write is in flight for this chat: every action is drawn disabled. */
    saving?: boolean
    /** An apply is in flight for this chat: the two apply items wait for it. */
    applying?: boolean
    /** Told that THIS menu asked for an apply: the tab's own save-then-apply line
     * belongs to the sequence it started, never to a later apply asked for here. */
    onApply?: (mode: 'session' | 'default') => void
  } = $props()

  /** Which dialog is open, `null` for none: one at a time, mounted only then. */
  let dialog = $state<'rename' | 'duplicate' | 'delete' | null>(null)

  /** Whether the menu is open; bits-ui owns the keyboard and the focus. */
  let open = $state(false)

  /** The profile names the store records: a new name is never one of them. */
  const existing = $derived(view.profiles.map((defined) => defined.name))

  /** What each action drags, read from the stores this view already holds. */
  const follows = $derived(followsOf(profile, view))

  /** The profiles that may become the default, for the delete's picker (L11 b). */
  const choices = $derived(defaultChoices(view, profile.name))

  /** The names a RENAME may take: every one except this profile's own. */
  const renameExisting = $derived(existing.filter((name) => name !== profile.name))

  /** The name a duplicate is offered: the source's own plus the page's word. */
  const suggestion = $derived(copyNameFor(profile.name, existing, copy.duplicateSuffix))

  /** Whether this profile already IS the global default: nothing to choose. */
  const isDefault = $derived(view.default_profile === profile.name)

  /** Whether this chat already uses it: nothing to apply here (L27). */
  const isUsed = $derived(usedName(view) === profile.name)

  /** A write of this chat is in flight: both dialogs and both applies wait. */
  const busy = $derived(saving || applying)

  /** Opens one dialog, and closes the menu it was chosen from. */
  function choose(which: 'rename' | 'duplicate' | 'delete'): void {
    if (busy) return
    open = false
    dialog = which
  }

  /**
   * Applies THIS profile: `session` moves this chat to it (L17, L23), `default`
   * asks the owner's own confirmation for the full global apply (L22). Nothing is
   * sent while an apply of this chat is in flight, and the card's profile is what
   * travels - never the one the chat already uses.
   */
  function apply(mode: 'session' | 'default'): void {
    if (busy || chatId === null) return
    open = false
    onApply?.(mode)
    void dispatchIntent(applyWrite(chatId, profile.name, mode))
  }
</script>

<DropdownMenu.Root bind:open>
  <ProfileTip text={copy.actionsTip}>
    <DropdownMenu.Trigger
      class="pvdots"
      aria-label={copy.actionsFor(profile.name)}
      disabled={busy}
    >
      <Icon name="more" size={15} />
    </DropdownMenu.Trigger>
  </ProfileTip>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      class="pvmenu"
      aria-label={copy.actionsFor(profile.name)}
      side="bottom"
      align="end"
      sideOffset={4}
    >
      {#if !isUsed}
        <ProfileTip text={copy.tipUseInChat} cls="pvmitem">
          <DropdownMenu.Item disabled={busy} onSelect={() => apply('session')}>
            {copy.apply.useInChat}
          </DropdownMenu.Item>
        </ProfileTip>
      {/if}
      {#if !isDefault}
        <ProfileTip text={copy.tipMakeDefault} cls="pvmitem">
          <DropdownMenu.Item disabled={busy} onSelect={() => apply('default')}>
            {copy.useAsDefault}
          </DropdownMenu.Item>
        </ProfileTip>
      {/if}
      <ProfileTip text={copy.tipRename} cls="pvmitem">
        <DropdownMenu.Item disabled={busy} onSelect={() => choose('rename')}>
          {copy.rename}
        </DropdownMenu.Item>
      </ProfileTip>
      <ProfileTip text={copy.tipDuplicate} cls="pvmitem">
        <DropdownMenu.Item disabled={busy} onSelect={() => choose('duplicate')}>
          {copy.duplicateAs(suggestion)}
        </DropdownMenu.Item>
      </ProfileTip>
      <ProfileTip text={copy.tipDelete} cls="pvmitem">
        <DropdownMenu.Item class="pvdanger" disabled={busy} onSelect={() => choose('delete')}>
          {copy.delete}
        </DropdownMenu.Item>
      </ProfileTip>
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>

{#if dialog === 'rename'}
  <ProfileRename
    {chatId}
    copy={copy.create}
    manage={copy}
    {follows}
    existing={renameExisting}
    profile={profile.name}
    saving={busy}
    onClose={() => (dialog = null)}
  />
{:else if dialog === 'duplicate'}
  <ProfileDuplicate
    {chatId}
    copy={copy.create}
    manage={copy}
    {existing}
    profile={profile.name}
    saving={busy}
    onClose={() => (dialog = null)}
  />
{:else if dialog === 'delete'}
  <ProfileDelete
    {chatId}
    manage={copy}
    {follows}
    {choices}
    profile={profile.name}
    saving={busy}
    onClose={() => (dialog = null)}
  />
{/if}

<style>
  /* The trigger is the head's quiet glyph: no fill, no border, the surface only on
     hover - the same weight as the tab's other quiet actions. */
  :global(.pvdots) {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
  }

  :global(.pvdots:hover:not(:disabled)) {
    background: var(--surface2);
    color: var(--text);
  }

  :global(.pvdots:disabled) {
    opacity: 0.55;
    cursor: not-allowed;
  }

  :global(.pvdots:focus-visible) {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }

  /* The menu card: app.css's `.menu` geometry under this component's own name, so
     no global rule reaches it. No `overflow: hidden`: an item's tooltip opens
     below it and must stay visible. The card is portaled to <body>, while Perfil
     opens inside the view modal (`.ovl`/`.dlg` at z-index 40/41): the menu must
     stack above that modal or it is painted behind the overlay and looks like
     the `...` opened nothing. */
  :global(.pvmenu) {
    min-width: 286px;
    padding: 6px 0;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--surface);
    box-shadow: var(--shadow);
    z-index: 50;
  }

  /* Every item is wrapped by the tab's tooltip, whose wrapper is an `inline-flex`
     box: that scoped rule outranks this sheet's `:global` one, so the items drew as
     ONE HORIZONTAL ROW (the maintainer's window). The wrapper's display is told
     through the property ProfileTip reads instead - a block that fills the card,
     one item under the other - and the `display` rule stays for the layout. */
  :global(.pvmitem) { display: block; }

  :global(.pvmitem) { --ptip-display: block; }

  :global(.pvmenu [role='menuitem']) { display: block; width: 100%; padding: 7px 12px; border: 0; border-radius: 0; background: transparent; color: var(--text); font-size: 13px; line-height: 1.4; text-align: left; white-space: nowrap; cursor: pointer; }

  :global(.pvmenu [role='menuitem']:hover),
  :global(.pvmenu [role='menuitem'][data-highlighted]) {
    background: var(--tint);
  }

  :global(.pvmenu [role='menuitem'].pvdanger) {
    color: var(--danger);
  }
</style>

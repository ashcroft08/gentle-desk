<script lang="ts">
  // One profile's quiet actions menu (profile-management T3, S5; T4, S6): the
  // actions it offers - the plain choice of the default profile, and the three
  // dialogs (rename, duplicate, delete).
  //
  // It is the app's own menu: bits-ui's DropdownMenu, so the trigger carries
  // `aria-haspopup` and `aria-expanded`, the items are menu items, the arrow keys,
  // Home and End move between them, Escape closes and gives the focus back - the
  // same control the sidebar's rows and the New workspace button use. The card is
  // `app.css`'s own `.menu`, which is what a menu in this app looks like.
  //
  // Every action is drawn DISABLED while a write of this chat is in flight, and one
  // dialog at a time is mounted (so a cancelled draft never survives). What each
  // dialog says comes from the stores the view already holds ([`followsOf`]): the
  // chains, the pin and the default are read, never guessed.
  //
  // Choosing the default (T4) is the ONE action with no dialog: it is a single
  // `profiles` write with only `active` changed, so the line under its item says
  // what it changes BEFORE it is chosen - which profile NEW chats start with, and
  // that a workspace pin can still outrank it. The item is not drawn at all on the
  // profile that already is the default: there is nothing to choose there.
  import { DropdownMenu } from 'bits-ui'
  import { dispatchIntent } from '../bridge'
  import type {
    ChatProfileDefinitionView_Serialize as Definition,
    ChatProfileView_Serialize as ChatProfile,
  } from '../contract/bindings'
  import type { ProfileCopy } from './copy'
  import ProfileDelete from './ProfileDelete.svelte'
  import ProfileDuplicate from './ProfileDuplicate.svelte'
  import ProfileRename from './ProfileRename.svelte'
  import Icon from '../icons/Icon.svelte'
  import { copyNameFor, defaultChoices, followsOf } from './manage'
  import { defaultWrite } from './write-intents'

  let {
    chatId = null,
    profile,
    view,
    copy,
    saving = false,
  }: {
    /** The chat whose own child performs the write, `null` while none is open. */
    chatId?: string | null
    /** The profile this menu belongs to, as the tab lists it. */
    profile: Definition
    /** The whole view: the neighbours are read from ITS stores, never from a guess. */
    view: ChatProfile
    /** The tab's own words, which carry the menu's and the dialogs' (T3). */
    copy: ProfileCopy
    /** A write is in flight for this chat: every action is drawn disabled. */
    saving?: boolean
  } = $props()

  /** Which dialog is open, `null` for none: one at a time, and mounted only then. */
  let dialog = $state<'rename' | 'duplicate' | 'delete' | null>(null)

  /** Whether the menu is open; bits-ui owns the keyboard and the focus. */
  let open = $state(false)

  /** The profile names the store records: a new name is never one of them. */
  const existing = $derived(view.profiles.map((defined) => defined.name))

  /** What each action drags, read from the stores this view already holds. */
  const follows = $derived(followsOf(profile, view))

  /** The profiles that may become the default, for the delete's picker (L11 b). */
  const choices = $derived(defaultChoices(view, profile.name))

  /** The names a RENAME may take: every one except this profile's own, which it
   * frees by taking another. */
  const renameExisting = $derived(existing.filter((name) => name !== profile.name))

  /** The name a duplicate is offered: the source's own plus the page's word. */
  const suggestion = $derived(
    copyNameFor(profile.name, existing, copy.duplicateSuffix),
  )

  /** Whether this profile already IS the global default, so there is nothing to
   * choose: the item is not drawn for it (the store's own `active` says so). */
  const isDefault = $derived(view.default_profile === profile.name)

  /** Opens one dialog, and closes the menu it was chosen from. */
  function choose(which: 'rename' | 'duplicate' | 'delete'): void {
    if (saving) return
    open = false
    dialog = which
  }

  /**
   * Marks THIS profile as the default (profile-management T4, S6): one `profiles`
   * write with only `active` changed, for the chat whose child performs it. It
   * applies nothing, so no dialog stands in the way and the menu closes at once.
   */
  function markDefault(): void {
    if (saving || chatId === null) return
    open = false
    void dispatchIntent(defaultWrite(chatId, profile.name))
  }
</script>

<DropdownMenu.Root bind:open>
  <DropdownMenu.Trigger
    class="pact-btn"
    aria-label={copy.actionsFor(profile.name)}
    disabled={saving}
  >
    <Icon name="more" size={15} />
  </DropdownMenu.Trigger>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      class="menu"
      aria-label={copy.actionsFor(profile.name)}
      side="bottom"
      align="end"
      sideOffset={4}
    >
      {#if !isDefault}
        <DropdownMenu.Item onSelect={markDefault}>
          {copy.markDefault}
        </DropdownMenu.Item>
        <!-- What the choice changes, in the menu itself: it is the one action
             here that opens no dialog, so its explanation has to travel with it. -->
        <p class="mdef-note">{copy.markDefaultNote}</p>
      {/if}
      <DropdownMenu.Item onSelect={() => choose('rename')}>
        {copy.rename}
      </DropdownMenu.Item>
      <DropdownMenu.Item onSelect={() => choose('duplicate')}>
        {copy.duplicateAs(suggestion)}
      </DropdownMenu.Item>
      <DropdownMenu.Item class="d" onSelect={() => choose('delete')}>
        {copy.delete}
      </DropdownMenu.Item>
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
    {saving}
    onClose={() => (dialog = null)}
  />
{:else if dialog === 'duplicate'}
  <ProfileDuplicate
    {chatId}
    copy={copy.create}
    manage={copy}
    {existing}
    profile={profile.name}
    {saving}
    onClose={() => (dialog = null)}
  />
{:else if dialog === 'delete'}
  <ProfileDelete
    {chatId}
    manage={copy}
    {follows}
    {choices}
    profile={profile.name}
    {saving}
    onClose={() => (dialog = null)}
  />
{/if}

<style>
  /* The trigger is the head's quiet second-row glyph: no fill, no border, and the
     surface only on hover - the same weight as the tab's other quiet actions. */
  :global(.pact-btn) {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
  }

  :global(.pact-btn:hover:not(:disabled)) {
    background: var(--surface2);
    color: var(--text);
  }

  :global(.pact-btn:disabled) {
    opacity: 0.55;
    cursor: not-allowed;
  }

  :global(.pact-btn:focus-visible) {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }

  /* The default choice's own line, inside the menu card and right under its item:
     the same quiet weight the tab's notes carry, wrapped instead of cut. */
  .mdef-note {
    max-width: 260px;
    margin: 0;
    padding: 2px 12px 6px;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.45;
    white-space: normal;
  }
</style>

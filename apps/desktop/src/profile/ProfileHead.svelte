<script lang="ts">
  // Which profile this chat runs, said in one glance (06-profile-tab.html, states 1
  // and 2): its name, the scope it carries, the line that says what that scope
  // means, and ONE short honest line about where the answer comes from - the chat's
  // own session file, never the channel (L8), so the maintainer's approximation
  // (L9) is on screen and not just in the code.
  //
  // A chat with no binding and no default profile draws no name and no tag: the
  // neutral line is the whole truth then, and inventing a name for it would be a
  // guess.
  //
  // Beside that line, and only for a chat that IS bound, one more quiet action
  // (profile-management T5, S7): `Unbind from this chat`, with the one line that
  // says what clearing does. A chat that binds nothing draws neither - there is
  // nothing to clear - and a clear that did not happen leaves its own one line
  // under the head, never the menu's and never a switch's.
  //
  // Its ONE action is the quiet `Nuevo perfil` (profile-management T1, S1): a
  // second-row action beside the name, drawn in the artboard's own place
  // (`design/profile-management/01-profile-actions.html`, `.pact` in the title
  // row) and nothing else. It owns the dialog it opens, so the action and the field
  // it needs cannot drift apart. A create that did not happen leaves one short line
  // under the head, the same one-notice-per-control rule the mode switch and the
  // editors follow.
  import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
  import type { ProfileCopy } from './copy'
  import ProfileCreate from './ProfileCreate.svelte'
  import ProfileUnbind from './ProfileUnbind.svelte'
  import { noticeLine } from './manage'
  import { usedName } from './rules'

  let { view, copy }: { view: ChatProfile; copy: ProfileCopy } = $props()

  /** The chat this view is of, which is what the create writes for. */
  const chat = $derived(view.chat_id)

  /** Whether a write is in flight: the create action is drawn disabled then. */
  const saving = $derived(view.saving)

  /** Whether the last create did not happen: one short line says so. */
  const createFailed = $derived(view.new_profile_failed)

  /**
   * The one line a rename, a duplicate or a delete that did not finish leaves
   * (profile-management T3, S9): the action, and the first of its writes that did
   * not happen - so the sentence never claims a write that did not happen either.
   */
  const manageLine = $derived(
    view.manage_notice === null ? null : noticeLine(copy, view.manage_notice),
  )

  /** Whether the create dialog is drawn: it is mounted only while it is. */
  let creating = $state<boolean>(false)

  /**
   * Opens the dialog, and never while a write is in flight: the button is drawn
   * disabled for it, and this guard keeps a keyboard, a scripted click or a test
   * from going around it (the same rule the editors' Save keeps).
   */
  function open(): void {
    if (saving) return
    creating = true
  }

  const name = $derived(usedName(view))
  /** Whether this chat bound a profile of its own, which is the tag's own rule. */
  const bound = $derived(view.bound !== null)
  const line = $derived(
    name === null ? copy.lineDefaultNone : bound ? copy.lineSession(name) : copy.lineDefault(name),
  )
</script>

<header class="head">
  <p class="kicker">{copy.kicker}</p>
  <div class="titlerow">
    {#if name !== null}
      <h2>
        <span class="pname">{name}</span>
        <span class="tag" class:here={bound}>{bound ? copy.tagSession : copy.tagDefault}</span>
      </h2>
    {/if}
    <!-- The tab's own create action: quiet, beside the name, second row. It and
         the dialog it opens live together here, because this is the one place
         that reaches the dialog. -->
    <div class="pact">
      <button class="act" type="button" disabled={saving} onclick={() => open()}>
        {copy.create.newProfile}
      </button>
    </div>
  </div>
  <p class="line">{line}</p>
  {#if bound && name !== null}
    <!-- The clear of this chat's own binding (T5, S7), beside the line that says
         which profile it uses: the action, its one line, and its answer. -->
    <ProfileUnbind {view} {name} />
  {/if}
  <p class="approx">{copy.approximation}</p>
  {#if createFailed}
    <!-- One short line, tied to this action: the profile was not created. -->
    <p class="fail" role="status">{copy.create.notSaved}</p>
  {/if}
  {#if manageLine !== null}
    <!-- The same one short line for the menu's three actions (T3): what was done
         and what was not, and the re-read truth below it. -->
    <p class="fail" role="status">{manageLine}</p>
  {/if}
</header>

{#if creating}
  <ProfileCreate
    chatId={chat}
    copy={copy.create}
    existing={view.profiles.map((profile) => profile.name)}
    current={usedName(view)}
    {saving}
    onClose={() => (creating = false)}
  />
{/if}

<style>
  /* The artboard's `.pv-head`: it shares the thread's width, so the view lines up
     with the conversation it describes. */
  .head {
    max-width: var(--chat-max);
    margin: 0 auto;
  }

  .kicker {
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  /* The artboard's `.pv-titlerow`: the name and the action share one row, and the
     action takes what is left (`margin-left: auto` in `.pact`). */
  .titlerow {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    margin: 2px 0 4px;
  }

  .pact {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 2px;
  }

  /* The artboard's `.btn.quiet`: the app's button shape, without the fill. */
  .act {
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 12.5px;
    padding: 4px 10px;
    cursor: pointer;
  }

  .act:hover:not(:disabled) {
    background: var(--surface2);
    color: var(--text);
  }

  .act:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .act:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }

  .fail {
    margin: 6px 0 0;
    color: var(--danger);
    font-size: 12px;
    line-height: 1.5;
  }

  h2 {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 0;
    font-size: 18px;
    font-weight: 600;
  }

  .pname {
    overflow-wrap: anywhere;
  }

  /* The house's tag: the scope is its WORD, and the colour only repeats it. */
  .tag {
    padding: 2px 8px;
    border: 1px solid currentColor;
    border-radius: 999px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
  }

  .tag.here {
    color: var(--accent);
  }

  .line {
    max-width: 640px;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }

  .approx {
    margin-top: 6px;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.5;
  }
</style>

<script lang="ts">
  // Clears THIS chat's session binding (profile-management T5, S7): the owner's own
  // `clear_profile_binding`, one click, no dialog - it writes no store and touches
  // no other chat, so there is nothing to confirm.
  //
  // It is drawn beside the head's line about which profile the chat uses, and ONLY
  // for a chat that IS bound (a chat that binds nothing has nothing to clear). The
  // one line under it says what the clear does before it is clicked: the launches
  // from now on go back to the profile this chat started with, a workspace pin can
  // still outrank the default, the profile and the other chats are unchanged, and
  // the orchestrator already running keeps its routing - the owner's own claim.
  //
  // A clear that did not happen (a busy owner, no profiles owner, a refusal, no
  // answer at all) leaves ONE line of its own here, and nothing else changes: the
  // flags the view carries are the truth about WHETHER it failed, and this is where
  // that answer is drawn.
  import { dispatchIntent } from '../bridge'
  import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { unbindCopy } from './unbind-copy'
  import { unbindWrite } from './write-intents'

  let {
    view,
    name,
  }: {
    /** The chat's own view: whose binding it is, and whether one is in flight. */
    view: ChatProfile
    /** The profile this chat uses, as the head's line already names it. */
    name: string
  } = $props()

  /** This action's own words, rebuilt in the language of the moment (D4). */
  const copy = $derived(unbindCopy(language.current))

  /** Whether the last clear of this chat's binding did not happen (T5). */
  const failed = $derived(view.binding_failed)

  /**
   * Clears the binding of the chat the view belongs to. The button is drawn
   * disabled while an apply or a clear of this chat is in flight - the owner serves
   * one of them at a time - so the guard here keeps a keyboard or a scripted click
   * from going around it.
   */
  function unbind(): void {
    if (view.applying) return
    void dispatchIntent(unbindWrite(view.chat_id))
  }
</script>

<div class="ubind">
  <button class="ub-act" type="button" disabled={view.applying} onclick={unbind}>
    {copy.unbind}
  </button>
  <p class="ub-note">{copy.unbindNote(name)}</p>
</div>
{#if failed}
  <!-- One honest line, tied to this action: the binding was not cleared. -->
  <p class="ub-fail" role="status">{copy.unbindFailed}</p>
{/if}

<style>
  /* The clear sits in the head's own column, right under the line that says which
     profile this chat uses: the quiet button, and its one line beside it. */
  .ubind {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 10px;
    margin-top: 6px;
  }

  .ub-note {
    flex: 1 1 320px;
    margin: 0;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.5;
  }

  /* The house's quiet button, a shade smaller: an action on this chat, not a tab. */
  .ub-act {
    flex: none;
    padding: 2px 8px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .ub-act:hover:not(:disabled) {
    background: var(--surface2);
    color: var(--text);
  }

  .ub-act:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .ub-act:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }

  .ub-fail {
    margin: 6px 0 0;
    color: var(--danger);
    font-size: 12px;
    line-height: 1.5;
  }
</style>

<script lang="ts">
  // The Profile tab of one chat, as the redesign reorders it (profile-management
  // T6a, artboard 01-profile-tab.html): the "Este chat" band (the profile this chat
  // runs, its one tag and its approximation as a tooltip), then the profiles - one
  // card per profile, each with its Orquestador, its Fallback, its subagents and
  // its mode - then the pin of this chat's worktree.
  //
  // What it WRITES is unchanged: an agent row's whole route, a chain, a new chain,
  // a profile's orchestration mode, a pin layer, and (through the menu) the two
  // applies. A card's Save sends its WHOLE bundle at once (T6b, L20): each write is
  // the same intent a section used to send alone, the profiles document's ones go
  // first and the fallback chain after them (T3's order), and - on the card of the
  // profile THIS chat uses - the session apply follows the writes (L24). A write
  // STORES its profile; an apply from the menu is the separate action, and it names
  // the profile of the CARD it was clicked from (L17).
  //
  // The owner's own confirmation for a global apply is drawn by `ProfileConfirm`,
  // verbatim, at the panel's level, because the child asks the chat, not a card.
  //
  // When it reads (L13): opening the tab asks ONCE for the foreground chat's view;
  // the window taking the focus back while the tab is open asks again, and so does
  // the unavailable state's own Try again. The asks are COALESCED like the Settings
  // panes' (`settings/files-changed.ts`): one read at a time, one queued, and
  // nothing at all once the tab closes. A chat with no id asks for nothing.
  import { dispatchIntent } from '../bridge'
  import type {
    ChatProfileApplyConfirmationView as Confirmation,
    ChatProfileView_Serialize as ChatProfile,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { coalesced, type CoalescedRead } from '../settings/files-changed'
  import { profileCopy } from './copy'
  import ProfileBand from './ProfileBand.svelte'
  import ProfileBody from './ProfileBody.svelte'
  import ProfileConfirm from './ProfileConfirm.svelte'
  import ProfileNotice from './ProfileNotice.svelte'
  import { panelState } from './rules'
  import {
    applyWrite,
    pinWrite,
    profileWrite,
    type Attempt,
    type ProfileWrite,
  } from './write-intents'

  let {
    chatId = null,
    view = null,
    models = [],
    active = false,
  }: {
    /** The foreground chat this view belongs to, or `null` while none is open. */
    chatId?: string | null
    /** The profile view Rust pushed for that chat, or `null`. */
    view?: ChatProfile | null
    /** The model catalog the composer's chip pushed, for the agent rows. */
    models?: Model[]
    /** Whether this is the tab on screen: a read happens only while it is. */
    active?: boolean
  } = $props()

  /** The tab's own words in the language the app holds (0.2.0, D4). */
  const copy = $derived(profileCopy(language.current))

  /** Whether a read has ANSWERED: before the first one, no view is not a failure. */
  let asked = $state<boolean>(false)
  // Not named `state`: inside a component `$state` would then read as a store
  // subscription of a local, and the rune itself is what this file needs.
  const shape = $derived(panelState(view, asked))

  /**
   * The profile the last commit of this tab named, which of the four kinds of write
   * it bundled, and the chat it was for: the answer's notice belongs to THAT
   * profile, never to every card the tab draws (L8). The flags the view carries
   * stay the truth about WHETHER a write failed; this only says whose it is.
   */
  let attempted = $state<(Attempt & { chat: string }) | null>(null)

  /**
   * The save-then-apply this tab asked for (L24), and the profile it was for: its
   * second call can fail after the first one landed, and that is a state of its
   * own - the profile IS saved and this chat was not updated.
   */
  let afterSave = $state<{ profile: string; chat: string } | null>(null)

  /** This open tab's read, so Try again and a window focus share one path. */
  let read: CoalescedRead | null = null

  /**
   * The chat this tab reads, as a VALUE. The parent hands `chatId` down off an
   * object that every state push replaces, so reading the prop subscribes to that
   * object: without this derived, each push - one per child event of a streaming
   * chat, and one per answered read - re-ran the read effect below and asked
   * again, a read loop that froze the window. A derived of a string changes only
   * when the string does.
   */
  const chat = $derived(chatId)

  /** The same attempt, as THIS chat's: another chat's failed write is not its own. */
  const attempt = $derived(attempted !== null && attempted.chat === chat ? attempted : null)

  /** Whether the apply of that sequence did not happen: the card's foot says it. */
  const applyAfterSaveFailed = $derived(
    afterSave !== null &&
      afterSave.chat === chat &&
      view !== null &&
      view.apply_notice !== null,
  )

  /** One ask for this chat's view, or nothing when there is no chat to ask about. */
  function ask(): Promise<void> {
    if (chat === null) return Promise.resolve()
    return dispatchIntent({ type: 'RefreshChatProfile', data: { chat_id: chat } })
  }

  // One read per open, one per focus, and none after the tab closes. The read is
  // built per activation, so a tab opened a second time reads again instead of
  // inheriting the cancelled one.
  $effect(() => {
    if (!active) return
    asked = false
    const current = coalesced(async () => {
      if (chat === null) return
      await ask()
      asked = true
    })
    read = current
    void current()
    const again = () => void current()
    window.addEventListener('focus', again)
    return () => {
      window.removeEventListener('focus', again)
      current.cancel()
      if (read === current) read = null
    }
  })

  /** The unavailable state's one action: the same coalesced read. */
  function tryAgain(): void {
    void read?.()
  }

  /** A card's menu asked for an apply of its own: the earlier sequence's line goes. */
  function forgetApplied(): void {
    afterSave = null
  }

  /**
   * Sends ONE card's bundle (T6b, L20, L24): the writes in the order the card built
   * them - the `profiles` document first, its fallback chain after - one exchange at
   * a time, so each write reads the store the previous one left. With `apply`, the
   * session apply of the SAME profile follows them, which is what makes saving the
   * card in use reach this chat. A failed dispatch is not thrown back: the view's
   * own flags say what did not happen, and the card draws its lines (S9).
   */
  async function save(profile: string, writes: ProfileWrite[], apply: boolean): Promise<void> {
    if (chat === null || view === null || view.saving || view.applying) return
    attempted = { profile, kinds: writes.map((write) => write.kind), chat }
    afterSave = null
    for (const write of writes) await dispatchIntent(profileWrite(chat, profile, write))
    if (!apply) return
    afterSave = { profile, chat }
    await dispatchIntent(applyWrite(chat, profile, 'session'))
  }

  /**
   * Writes ONE pin layer of this chat's WORKTREE (profiles-editor T6): the chat
   * the tab is about, the layer the user chose (`local` or `repo`) and the
   * profile that layer should hold, or `null` to clear it.
   */
  function savePin(source: string, profile: string | null): void {
    if (chat === null || view === null || view.saving) return
    void dispatchIntent(pinWrite(chat, source, profile))
  }

  /**
   * The child's own dialog, as the last answer carried it (L30 ruling 2). Its
   * text is drawn exactly as it arrived: this tab never translates it.
   */
  const confirmation = $derived<Confirmation | null>(view?.apply_confirmation ?? null)
</script>

<div class="pv">
  <div class="pvin">
    {#if shape === 'reading'}
      <!-- The first read of a freshly opened tab: quiet, never an error. -->
      <p class="pvquiet">{copy.reading}</p>
    {:else if shape === 'unavailable'}
      <!-- This chat's child did not answer, or no store could be read. -->
      <div class="pvnotice">
        <ProfileNotice
          title={copy.unavailable}
          why={copy.unavailableWhy}
          tryAgain={copy.tryAgain}
          onTryAgain={tryAgain}
        />
      </div>
    {:else if view !== null}
      <!-- Keyed by chat: another chat's profile starts from its own first card,
           never from the one the reader left open. -->
      {#key view.chat_id}
        <div class="pvcol">
          <ProfileBand {view} {copy} />
          <!-- The apply outcomes are evidence, not explanation (L26): a line per
               answer that wrote nothing, and the child's own notes when one ran.
               An apply that followed a save has its own line on that card, so it
               is never doubled here (L24). -->
          {#if view.apply_notice !== null && !applyAfterSaveFailed}
            <p class="pvfail" role="status">{copy.apply.notices[view.apply_notice]}</p>
          {/if}
          {#if view.apply_answer !== null && view.apply_answer.notes.length > 0}
            <div class="pvanswers" role="status">
              {#each view.apply_answer.notes as note}
                <p class="pvanswer">{note}</p>
              {/each}
            </div>
          {/if}
          <ProfileBody
            {view}
            {copy}
            {chatId}
            {models}
            saving={view.saving}
            applying={view.applying}
            attempted={attempt}
            chainFailed={view.chain_failed}
            newChainFailed={view.new_chain_failed}
            agentsFailed={view.agents_failed}
            modeFailed={view.save_failed}
            controlledFailed={view.controlled_failed}
            pinFailed={view.pin_failed}
            applyFailedIn={applyAfterSaveFailed ? (afterSave?.profile ?? null) : null}
            onSave={save}
            onApply={forgetApplied}
            onSavePin={savePin}
          />
        </div>
      {/key}
    {/if}

    <!-- The channel's own question, over the panel, in its own words (T3b, L30
         ruling 2): its title, its message, and the app's two buttons. It draws
         nothing while there is no dialog. -->
    <ProfileConfirm chatId={chat} {confirmation} copy={copy.apply} />
  </div>
</div>

<style>
  /* The artboard's `.pv`: the view fills the panel and scrolls its own body. */
  .pv {
    display: flex;
    flex-direction: column;
    flex: 1 1 0;
    min-height: 0;
    background: var(--bg);
  }

  .pvin {
    flex: 1 1 0;
    min-height: 0;
    padding: 22px 24px 26px;
    overflow: auto;
    scrollbar-gutter: stable;
  }

  /* The artboard's `.col`: the thread's width, so the view lines up with the chat. */
  .pvcol {
    max-width: var(--chat-max);
    margin: 0 auto;
  }

  .pvnotice {
    max-width: var(--chat-max);
    margin: 0 auto;
  }

  .pvquiet {
    max-width: var(--chat-max);
    margin: 0 auto;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.5;
  }

  .pvfail {
    margin: 10px 0 0;
    color: var(--danger);
    font-size: 12px;
    line-height: 1.5;
  }

  .pvanswers { margin-top: 10px; color: var(--text); font-size: 12px; line-height: 1.55; }

  .pvanswer {
    margin: 0;
    white-space: pre-wrap;
  }
</style>

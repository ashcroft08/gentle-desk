<script lang="ts">
  // The Updates pane (0.1.12, S2, S3, S4, S7; 0.8.1 settings-polish S6, S8): TWO
  // cards, from the check the dialog's one load ran when it opened
  // (settings-snapshot). Nothing here checks on its own, so a pane that is visited
  // while the load is still on its way says so quietly and never blocks.
  //
  // The first card is the two rows - this app and Gentle Shell - each with what
  // it runs, what is published and its own action, the tag that summarises them,
  // the sentence of a read that failed, and when it all was last read (S8).
  // The rules that pick a shape live in `./updates`; the rows are drawn by
  // `UpdateRows.svelte`.
  //
  // The second group is "Update extensions" (D14; packages-status T2, S1, S3; T6,
  // S6, S7), drawn by `ExtensionsBlock.svelte`: the shell's updater with pi's
  // `--extensions` flag only touches the packages the shell has installed, so that
  // button is always offered - but WHICH of them are behind is knowable while a
  // chat is open, through pi's own check. So the block counts and names them, says
  // they are up to date only when pi's own check ran for the whole listing, says
  // nobody has checked yet when it did not, says the read could not run when it
  // could not, and keeps the approved honest sentence plus its condition when
  // nothing asked. Same chats-closed gate.
  //
  // The terminal actions are the shell's own - `update` on pi's row and `upgrade`
  // on the shell's (S7) - and both are DEAD while any chat is open (S4), with the
  // reason written under the rows: a chat whose child is mid-turn must not have its
  // pi change underneath. "Check again" only ever asks for a check; no update is
  // installed from here, and it is never held back by the gate because reading
  // changes nothing. One press asks TWO things (packages-status T6, S7): the
  // dialog's one coalesced load, and pi's own explicit check, whose answer arrives
  // as a pushed packages slice.
  //
  // Under each button is one quiet mono line with the exact line Rust will start -
  // `gentle-shell ...` - read from the one table in `./update-commands`. A
  // terminal that refuses answers with its own line, drawn here as it always was,
  // under the button that asked and cleared by the next one.
  //
  // "Skip this version" (S1, S2, D9) is the quiet one: a plain secondary `.btn` on
  // the row whose version is the newest on offer, and "Stop skipping" once that row
  // publishes the version the user skipped. Both are intents the bridge answers,
  // and the pane asks for the dialog's one read again after them, so the card shows
  // the skip it just made.
  import { checkPackages, dispatchIntent } from '../bridge'
  import type {
    PackagesView_Serialize as PackagesView,
    UpdateRunView_Serialize as UpdateRunView,
    UpdatesView_Serialize as UpdatesView,
  } from '../contract/bindings'
  import { ago, isJustNow } from '../home/ago'
  import { language } from '../i18n/language.svelte'
  import ExtensionsBlock from './ExtensionsBlock.svelte'
  import ChatsGate from './ChatsGate.svelte'
  import UpdateRows from './UpdateRows.svelte'
  import UpdateRunBlock from './UpdateRunBlock.svelte'
  import { commandAction, commandLine } from './update-commands'
  import { cardOf, type RowAction } from './updates'
  import { updatesCopy } from './updates-copy'

  let {
    updates,
    updateRun = null,
    openChats = 0,
    workingChats = 0,
    refreshing = false,
    onRefresh = () => {},
  }: {
    /** The check as the dialog's one load answered, or null before any read. */
    updates: UpdatesView | null
    /** The in-app update run slice, or null before any run (T3, S3). */
    updateRun?: UpdateRunView | null
    /** How many chats are open: the Update gate (S4). */
    openChats?: number
    /** How many of them are mid-turn: the close button leaves those open (close-chats S3). */
    workingChats?: number
    /** Whether a load the user asked for is in flight: the checking line. */
    refreshing?: boolean
    /** Asks the dialog for one more load: the pane's only read path. */
    onRefresh?: () => void
  } = $props()

  /** The pane's own words in the language the app holds (0.2.0, D4). */
  const copy = $derived(updatesCopy(language.current))

  const card = $derived(cardOf(updates, copy))
  /** Whether a check is on its way: the pushed one, or the one the user asked for. */
  const checking = $derived(card.checking || refreshing)
  const blocked = $derived(openChats > 0)
  const running = $derived(updateRun?.running === true)
  const rowsRun = $derived(
    updateRun !== null && (updateRun.action === 'Update' || updateRun.action === 'UpgradeShell')
      ? updateRun
      : null,
  )
  const extensionsRun = $derived(
    updateRun !== null && updateRun.action === 'UpdateExtensions' ? updateRun : null,
  )
  const hint = $derived(copy.gateHint(openChats))
  const hintId = 'updates-gate'

  /** The extensions line, which needs no version, so a dialog that has not
   * checked yet still says it. */
  const extensionsLine = commandLine('UpdateExtensions')

  /** The packages slice the dialog's one read answered, or null when it read none. */
  const packages = $derived(updates?.packages ?? null)

  /**
   * What the pushed packages slice says, as one comparable value (T6, S7): the
   * explicit check's result arrives as a PUSH, so this is how "the push changed"
   * is read - and it changes only when the slice does, never on a push that
   * carried something else.
   */
  function packagesTag(slice: PackagesView | null): string {
    if (slice === null) return ''
    const { available, unknown, unchecked, truncated, checked, behind } = slice
    return JSON.stringify({ available, unknown, unchecked, truncated, checked, behind })
  }

  /**
   * The tag the pushed slice had when the user pressed, and null when no check of
   * theirs is out: the block's quiet "Comprobando..." is derived from it, so
   * nothing polls and the line lasts exactly until the pushed slice changes.
   */
  let pressedPackages = $state<string | null>(null)
  const checkingPackages = $derived(
    pressedPackages !== null && packagesTag(packages) === pressedPackages,
  )

  /**
   * "Check again" (packages-status T6, S7): ONE press asks both - the dialog's one
   * coalesced snapshot load, and pi's own explicit check, which answers at once and
   * delivers its result as the pushed packages slice. The card's readiness never
   * waits for that check.
   *
   * That is also why the line is cleared by the PUSH and not by the call: a call
   * that resolves at once would take "Comprobando..." away before pi had even run.
   * With no chat open nothing can answer, so nothing is claimed; and a refused
   * command answers nothing, so the line stops rather than wait for a push that
   * will never come.
   */
  async function check(): Promise<void> {
    onRefresh()
    if (openChats > 0) pressedPackages = packagesTag(packages)
    if ((await checkPackages()) === null) pressedPackages = null
  }

  /** The card's one tag: something newer, nothing newer, or a row nobody read. */
  const tag = $derived(
    card.available
      ? { text: copy.updateAvailable, tone: 'warn' }
      : card.partial
        ? { text: copy.notCheckedTag, tone: 'quiet' }
        : { text: copy.upToDate, tone: 'ok' },
  )

  /**
   * The last-checked line (S8, D11): the house's own age rule, never a second
   * formatter. It is composed when the line is drawn and never on a ticker, like
   * the welcome's rows, so a dialog left open repeats what it said.
   */
  const checkedLine = $derived.by(() => {
    const ms = card.checkedMs
    if (ms === null) return copy.checkedNever
    const now = Date.now()
    return copy.checkedAt(ago(language.current, now, ms), isJustNow(now, ms))
  })

  async function open(action: RowAction): Promise<void> {
    if (blocked || running) return
    await dispatchIntent({ type: 'RunUpdateAction', data: { action: commandAction(action) } })
  }

  /** The same in-app run, with pi's `--extensions` flag passed through. */
  async function extensions(): Promise<void> {
    if (blocked || running) return
    await dispatchIntent({ type: 'RunUpdateAction', data: { action: 'UpdateExtensions' } })
  }

  async function stop(): Promise<void> {
    await dispatchIntent({ type: 'StopUpdateRun' })
  }

  async function clear(): Promise<void> {
    await dispatchIntent({ type: 'ClearUpdateRun' })
  }

  /**
   * Skips the version on offer: the one that row publishes, never one this pane
   * guessed. Nothing is installed or uninstalled by it - the next check simply
   * stops offering that version - and the dialog's one read is asked again so the
   * card draws the skip it just made.
   */
  async function skip(version: string): Promise<void> {
    await dispatchIntent({ type: 'SkipUpdate', data: { version } })
    onRefresh()
  }

  /** Stops skipping that version, so the next check offers it again. */
  async function unskip(): Promise<void> {
    await dispatchIntent({ type: 'UnskipUpdate' })
    onRefresh()
  }
</script>

{#if card.checked && !refreshing}
  <div class="card updates">
    <div class="head">
      <span class="tag {tag.tone}">{tag.text}</span>
    </div>
    <UpdateRows
      rows={card.rows}
      {copy}
      {blocked}
      {running}
      {hintId}
      onAction={(action) => void open(action)}
      onSkip={(version) => void skip(version)}
      onUnskip={() => void unskip()}
    />
    {#if rowsRun !== null}
      <UpdateRunBlock
        run={rowsRun}
        {copy}
        onStop={() => void stop()}
        onClear={() => void clear()}
      />
    {/if}
    {#if blocked}
      <ChatsGate {hint} {hintId} {copy} {workingChats} />
    {:else if card.terminal}
      <p class="note">{copy.updateInTerminal}</p>
    {/if}
    <p class="versions">{checkedLine}</p>
    <div class="acts">
      <button class="btn" type="button" id="settings-control-updates-check" onclick={() => void check()}>{copy.checkAgain}</button>
    </div>
  </div>
{:else}
  <!-- Before the first answer, and while a check runs: a quiet line while it runs,
       when the rows were last read, and the check button. The pane never waits,
       and the last time is NOT erased by the check on its way. -->
  {#if checking}
    <p class="quiet" role="status">{copy.checking}</p>
  {/if}
  <p class="versions">{checkedLine}</p>
  <div class="acts">
    <button class="btn" type="button" id="settings-control-updates-check" onclick={() => void check()}>{copy.checkAgain}</button>
  </div>
  {#if blocked}
    <ChatsGate {hint} {hintId} {copy} {workingChats} />
  {/if}
{/if}

<!-- The extensions block: pi's own check when it could ask (packages-status T2),
     the "not checked yet" state (T6, S6), and the approved honest sentence plus
     its condition when it could not (S3). -->
<ExtensionsBlock
  {packages}
  checking={checkingPackages}
  {blocked}
  {running}
  {hintId}
  line={extensionsLine}
  onExtensions={() => void extensions()}
  {copy}
/>
{#if extensionsRun !== null}
  <UpdateRunBlock
    run={extensionsRun}
    {copy}
    onStop={() => void stop()}
    onClear={() => void clear()}
  />
{/if}

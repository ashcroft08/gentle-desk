<script lang="ts">
  // The status row's CLOCK (design/composer-dock S1; sheet D of
  // 02-mode-picker): the row lives in the pane's dock, fixed above the composer
  // and outside the scrolling thread, so it never scrolls away and a new chat
  // draws it too. It shares
  // the reasoning row's anatomy instead of growing a third visual language - a
  // thin spinner, the word, the seconds - faint, 11.5px, no card, no glyph soup.
  //
  // The ROW is permanent since sheet D: the chat always has it, and the session
  // mode control sits at its right edge whether the chat is working or idle. Only
  // this side of it belongs to the turn - the clock is drawn while the mark is
  // `Working` and nothing at all is drawn while it is not. The rotating body of
  // the clock is below; the row and the control are `./SessionModeControl`'s, and
  // what it draws is what this file hands it.
  //
  // The clock is the WEB's: it counts from the moment the chat's mark BECOMES
  // working and stops when the mark leaves, which is why the contract carries no
  // timestamp for it and the thread gains no field. The line disappears with the
  // turn; a mark that is not `Working` (opening, queued, ended) is another line's
  // business (`./Activity`).
  import type {
    ChatActivityMark,
    HelpersView_Serialize as Helpers,
    PanelJobView_Serialize as Job,
    PanelReviewView as Review,
    SessionModeView_Serialize as SessionModeView,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import SessionModeControl from './SessionModeControl.svelte'
  import StatusChips from './StatusChips.svelte'
  import { threadCopy } from './copy'

  let {
    mark = null,
    chatId = null,
    sessionMode = null,
    helpers = null,
    jobs = null,
    review = null,
    jobsCanCancel = false,
    onOpenAgents = () => {},
    onOpenActivity = () => {},
  }: {
    mark?: ChatActivityMark | null
    /** The foreground chat the write names, or `null` while none is open. */
    chatId?: string | null
    /** What that chat's child reported (T3b), or `null` when nothing answered. */
    sessionMode?: SessionModeView | null
    /** The chat's helpers for the status row popover. */
    helpers?: Helpers | null
    /** The chat's background jobs for the status row popover. */
    jobs?: Job[] | null
    /** The chat's review-mode slice for the status row popover. */
    review?: Review | null
    /** Whether the child advertises `cancel_job` for the jobs popover. */
    jobsCanCancel?: boolean
    /** Opens the Agents modal from the helpers popover. */
    onOpenAgents?: () => void
    onOpenActivity?: (id: string) => void
  } = $props()

  /** The line's own word in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))

  /** How long the chat has been working, in whole seconds. */
  let seconds = $state(0)

  // One clock per turn: it starts the moment the mark becomes `Working`, ticks
  // while the line is drawn, and is thrown away - never left running - the moment
  // the mark changes. A remount starts from zero, which is the turn's own zero.
  $effect(() => {
    if (mark !== 'Working') {
      seconds = 0
      return
    }
    const start = Date.now()
    seconds = 0
    const tick = setInterval(() => {
      seconds = Math.floor((Date.now() - start) / 1000)
    }, 1000)
    return () => clearInterval(tick)
  })
</script>

<!-- The row is always there (sheet D): the control on the right always, the
     clock on the left only while the mark is `Working`, and nothing standing in
     for the clock when it is not. -->
<SessionModeControl {chatId} {sessionMode}>
  {#if mark === 'Working'}
    <span class="spin" aria-hidden="true"></span>
    <span class="t">{copy.working}</span>
    <span class="n" aria-hidden="true">{seconds}s</span>
  {/if}
  <StatusChips {helpers} {jobs} {review} {jobsCanCancel} {onOpenAgents} {onOpenActivity} />
</SessionModeControl>

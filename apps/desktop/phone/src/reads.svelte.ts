// The phone's two one-shot reads, as the shell drives them (phone-sessions S1, S2,
// S6): the saved list, for the chip that is on, and one stored session's
// transcript, by the opaque id the address carries.
//
// Neither is a stream, so neither reconnects itself: the two moments the answer
// most changed are watched here instead - a phone that walked out of its tailnet
// and came back, and a page that came to the front (`live.ts`'s own rule, applied
// to the reads). The list is asked by the ROUTE and the FILTER and never by a
// chat's snapshot, which is what keeps it off the SSE pushes (S6).
//
// A read that comes back refused keeps what the page already holds and raises the
// band: what last arrived is still shown, the rule every screen of this build
// follows. A late answer for a chip or a screen the reader already left is
// dropped instead of drawn, so a number can never belong to another filter.
//
// It is a rune module (the same shape as `composer/voice.svelte.ts`), called once
// during the component's init.

import type {
  PhoneSavedThreadView_Serialize as SavedThread,
  PhoneSavedView_Serialize as SavedView,
} from '../../src/phone/contract'
import { savedUrl, sessionUrl } from './api'
import { get, savedThreadOf, savedViewOf } from './read'
import type { Route } from './routes'

/** What the reads watch, and what they ask with: the shell's and the chips'. */
export type ReadsHost = {
  /** The open screen: the history and one stored session are what it keys. */
  route: () => Route
  /** The workspace chip that is on: the saved list is asked with its opaque id. */
  filter: () => string | null
  /** Whether the address has been read yet: nothing is asked for before it is. */
  ready: () => boolean
}

export function createReads(host: ReadsHost) {
  /** The saved list: one read, kept across screens (the chips and the row draw
   *  from it on the inbox too). */
  let saved = $state<SavedView | null>(null)
  /** One stored session's transcript, `null` until its read answers. */
  let thread = $state<SavedThread | null>(null)
  /** That read answered 404: the session left the computer's store (S3). */
  let gone = $state(false)
  /** The last one-shot read failed: the reconnect band says so over the last list. */
  let failed = $state(false)
  /** How many times the reads have been asked for again (a retry, or a return). */
  let asks = $state(0)

  // The two moments the answer most likely changed, and the only ones that ask
  // again on their own: a phone that walked out of its tailnet and came back, and
  // a page that came to the front.
  $effect(() => {
    const again = () => (asks += 1)
    const onVisible = () => {
      if (document.visibilityState === 'visible') asks += 1
    }
    window.addEventListener('online', again)
    window.addEventListener('visibilitychange', onVisible)
    return () => {
      window.removeEventListener('online', again)
      window.removeEventListener('visibilitychange', onVisible)
    }
  })

  // One read per screen, one per explicit retry. The saved LIST is read by the
  // three screens that draw anything of it: the inbox (its one row and the
  // chips), the history (the list) and one stored session (the chrome, the row
  // that names it, and the chips behind the arrow). A page opened straight at
  // `#/history/<id>` has no other snapshot to take the desktop's look from.
  $effect(() => {
    const here = host.route()
    const chip = host.filter()
    const ask = asks
    // The address is read once on mount, and only then is there a screen to read
    // for: without this, a page opened straight at `#/chat/…` asked for the saved
    // list on its way through the inbox it is not showing (S6).
    if (!host.ready()) return
    if (here.kind === 'inbox' || here.kind === 'history' || here.kind === 'saved') {
      void loadSaved(chip)
    }
    if (here.kind === 'saved') void loadThread(here.session, ask)
  })

  /** The saved list, for the chip that is on (or for all of them). */
  async function loadSaved(workspace: string | null): Promise<void> {
    const answer = await get(savedUrl(workspace))
    if (host.filter() !== workspace) return
    const view = answer.ok ? savedViewOf(answer.data) : null
    if (view === null) {
      failed = true
      return
    }
    saved = view
    failed = false
  }

  /** One stored session's transcript, by the opaque id the address carries. */
  async function loadThread(session: string, ask: number): Promise<void> {
    const answer = await get(sessionUrl(session))
    if (asks !== ask) return
    if (!answer.ok) {
      if (answer.failure === 'missing') {
        gone = true
        failed = false
      } else {
        failed = true
      }
      return
    }
    const view = savedThreadOf(answer.data)
    if (view === null) {
      failed = true
      return
    }
    thread = view
    gone = false
    failed = false
  }

  /** A screen was left: what this module alone can let go, it lets go (S6). */
  function drop(): void {
    thread = null
    gone = false
    failed = false
  }

  return {
    get saved() {
      return saved
    },
    get thread() {
      return thread
    },
    get gone() {
      return gone
    },
    get failed() {
      return failed
    },
    /** How many saved sessions the chip that is on matches: the inbox row's number. */
    get total() {
      return saved?.total ?? 0
    },
    drop,
  }
}

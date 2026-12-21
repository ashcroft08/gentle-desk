// The phone's two one-shot reads, as the shell drives them (phone-sessions S1, S2,
// S6; pwa-parity S3): the saved list, for the chip and the search that are on, and
// one stored session's transcript, by the opaque id the address carries.
//
// Neither is a stream, so neither reconnects itself: the two moments the answer
// most changed are watched here instead - a phone that walked out of its tailnet
// and came back, and a page that came to the front (`live.ts`'s own rule, applied
// to the reads). The list is asked by the ROUTE, the FILTER and the SEARCH and
// never by a chat's snapshot, which is what keeps it off the SSE pushes (S6).
//
// The search box is read here, debounced: the list is asked once the typing
// settles (250 ms) and the server matches over every stored session, so no
// client-side narrowing of the loaded page exists. `loadMore` asks the next page
// with the offset the rows on screen add up to, dropping what an already-known id
// covers so a list that moved under the offset cannot draw a row twice.
//
// A read that comes back refused keeps what the page already holds and raises the
// band: what last arrived is still shown, the rule every screen of this build
// follows. A late answer for a chip, a search or a screen the reader already left
// is dropped instead of drawn, so a number can never belong to another filter.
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

/** How long the search box may keep typing before the list is asked again. */
export const SEARCH_SETTLE_MS = 250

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
  /** What the search pill holds, as typed. */
  let query = $state('')
  /** The search the list on screen was asked with: the debounced value. */
  let settled = $state('')
  /** A load-more page is on the wire. */
  let loadingMore = $state(false)
  /** An earlier transcript page is on the wire (pwa-parity S4). */
  let loadingEarlier = $state(false)
  /** The last page added no row the screen did not hold: more would repeat. */
  let moreBlocked = $state(false)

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

  // The search box: asked once the typing settles, and forgotten the moment the
  // history is left, so the inbox counts the whole history again.
  $effect(() => {
    if (host.route().kind !== 'history') {
      if (query !== '' || settled !== '') {
        query = ''
        settled = ''
      }
      return
    }
    const text = query.trim()
    if (text === settled) return
    const timer = setTimeout(() => {
      settled = text
    }, SEARCH_SETTLE_MS)
    return () => clearTimeout(timer)
  })

  // One read per screen, one per explicit retry, one per search that settled. The
  // saved LIST is read by the three screens that draw anything of it: the inbox
  // (its one row and the chips), the history (the list) and one stored session
  // (the chrome, the row that names it, and the chips behind the arrow). A page
  // opened straight at `#/history/<id>` has no other snapshot to take the
  // desktop's look from.
  $effect(() => {
    const here = host.route()
    const chip = host.filter()
    const ask = asks
    const text = settled
    // The address is read once on mount, and only then is there a screen to read
    // for: without this, a page opened straight at `#/chat/…` asked for the saved
    // list on its way through the inbox it is not showing (S6).
    if (!host.ready()) return
    if (here.kind === 'inbox' || here.kind === 'history' || here.kind === 'saved') {
      void loadSaved(chip, text)
    }
    if (here.kind === 'saved') void loadThread(here.session, ask)
  })

  /** The saved list, for the chip and the search that are on (or for all of them). */
  async function loadSaved(workspace: string | null, text: string): Promise<void> {
    const answer = await get(savedUrl(workspace, { query: text }))
    if (host.filter() !== workspace || settled !== text) return
    const view = answer.ok ? savedViewOf(answer.data) : null
    if (view === null) {
      failed = true
      return
    }
    saved = view
    moreBlocked = false
    failed = false
  }

  /** Asks the next page of the list on screen: the offset is what it already holds. */
  async function loadMore(): Promise<void> {
    if (loadingMore || moreBlocked || saved === null) return
    if (saved.rows.length >= saved.total) return
    const chip = host.filter()
    const text = settled
    const shown = saved
    loadingMore = true
    const answer = await get(savedUrl(chip, { offset: shown.rows.length, query: text }))
    loadingMore = false
    if (host.filter() !== chip || settled !== text || saved === null) return
    const view = answer.ok ? savedViewOf(answer.data) : null
    if (view === null) {
      failed = true
      return
    }
    const known = new Set(shown.rows.map((row) => row.id))
    const fresh = view.rows.filter((row) => !known.has(row.id))
    // The list moved under the offset and the page brought nothing new: stop
    // asking instead of asking the same rows for ever.
    if (fresh.length === 0 && view.rows.length > 0) moreBlocked = true
    saved = {
      ...shown,
      rows: [...shown.rows, ...fresh],
      total: view.total,
      workspaces: view.workspaces,
    }
    failed = false
  }

  /** Asks the page older than the rows the transcript already holds
   *  (pwa-parity S4): the cursor is how many rows are loaded, and the answer's
   *  rows are prepended so the reader keeps their place. */
  async function loadEarlier(): Promise<void> {
    const here = host.route()
    if (here.kind !== 'saved' || loadingEarlier || thread === null) return
    if (thread.state !== 'Ready' || !thread.more) return
    const ask = asks
    const shown = thread
    loadingEarlier = true
    const answer = await get(sessionUrl(here.session, shown.items.length))
    loadingEarlier = false
    if (asks !== ask || thread !== shown) return
    const view = answer.ok ? savedThreadOf(answer.data) : null
    if (view === null) {
      failed = true
      return
    }
    thread = { ...shown, items: [...view.items, ...shown.items], more: view.more }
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

  /** Types in the search pill: the effect above asks for the list once it settles. */
  function setQuery(text: string): void {
    query = text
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
    /** How many saved sessions the chip and the search match: the inbox row's number. */
    get total() {
      return saved?.total ?? 0
    },
    /** The search pill's text, as typed. */
    get query() {
      return query
    },
    /** Whether more rows are left to ask for. */
    get hasMore() {
      return saved !== null && !moreBlocked && saved.rows.length < saved.total
    },
    get loadingMore() {
      return loadingMore
    },
    get loadingEarlier() {
      return loadingEarlier
    },
    setQuery,
    loadMore,
    loadEarlier,
    drop,
  }
}

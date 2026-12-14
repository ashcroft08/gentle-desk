// The workspace chips, and the reader's place in the history (phone-sessions S8;
// artboard A2, G1-G3).
//
// The filter is the SHELL's, not a screen's: one chip narrows the inbox's cards and
// the history together, and the chip's OPAQUE id - never a label, never a path - is
// what the history is asked with (the filtering itself is the server's). The row
// does not shrink and never reorders: a workspace whose saved session was just
// opened on the computer leaves the saved list, and its chip, the one a thumb may
// be on, stays exactly where it was.
//
// It is also where the reader comes BACK to: the chip that was on, the list's
// scroll position and the row that was opened all survive a visit to a session, so
// the return puts the reader where they were instead of at the top of an unfiltered
// list.
//
// It is a rune module (the same shape as `composer/voice.svelte.ts`), called once
// during the component's init. Nothing here filters a list: the rows arrive
// filtered by the server.

import type {
  PhoneChatView_Serialize as Chat,
  PhoneSavedChatView_Serialize as SavedRow,
  PhoneWorkspaceView,
} from '../../src/phone/contract'
import type { Chip } from './history'
import { chips as chipsOf, labelOf, sameChips, unionChips } from './history'
import { HISTORY, type Route } from './routes'

/** What the chips draw from, and where a choice takes the reader. */
export type ChipsHost = {
  /** The open screen: the chips narrow two of them, and a choice may leave one. */
  route: () => Route
  /** The workspaces this page has seen: the open chats' and the saved list's. */
  world: () => { chats: readonly Chat[]; workspaces: readonly PhoneWorkspaceView[] }
  /** The shell's own move: one chip is one screen, and a choice goes back. */
  move: (next: Route, push: boolean) => void
}

export function createChips(host: ChipsHost) {
  /** The workspace chip that is on: the shell's, so both screens share it. */
  let filter = $state<string | null>(null)
  /**
   * The chips, as one row that does not shrink (S8): the workspaces this page has
   * seen with an open chat or a saved session, updated by every snapshot and never
   * reordered by a filter - a chip that moved under a thumb is how a reader filters
   * by the wrong workspace.
   */
  let chips = $state<Chip[]>([])
  /** Where the reader was in the history, and which row they opened (S8). */
  let scroll = $state(0)
  let focus = $state<string | null>(null)

  $effect(() => {
    const world = host.world()
    const next = unionChips(chips, chipsOf(world.chats, world.workspaces))
    if (!sameChips(next, chips)) chips = next
  })

  /** The label of the chip that is on: the subtitle and the history's foot name it. */
  const label = $derived(labelOf(chips, filter))

  /** The chips belong to the screens they narrow (S8): the inbox and the history. */
  const shown = $derived(host.route().kind === 'inbox' || host.route().kind === 'history')

  /** One workspace chip: it narrows the cards and the history together (S8). */
  function choose(id: string | null): void {
    if (filter === id) return
    filter = id
    // A different filter is a different list: the saved one is asked again, and
    // the reader's place in the list starts over.
    scroll = 0
    focus = null
    if (host.route().kind === 'saved') host.move(HISTORY, true)
  }

  /** Opens one stored session: its read-only screen, one level under the history. */
  function open(row: SavedRow): void {
    focus = row.id
    host.move({ kind: 'saved', session: row.id }, true)
  }

  return {
    get list() {
      return chips
    },
    get filter() {
      return filter
    },
    get label() {
      return label
    },
    get shown() {
      return shown
    },
    get scroll() {
      return scroll
    },
    get focus() {
      return focus
    },
    choose,
    open,
    /** The list was scrolled: where the reader is, for the return (S8). */
    scrolled(top: number) {
      scroll = top
    },
  }
}

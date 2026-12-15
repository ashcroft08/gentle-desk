// The rail's index snapshot, held while the index revision does not move
// (stream-perf S7): Rust rebuilds its arrays on every push, and a text delta in
// the chat must not re-diff one button per user message or re-run tickTops.

import type { UserIndexEntryView } from '../contract/bindings'

export type RailSource = {
  revision: number | string | null
  entries: UserIndexEntryView[]
  rows: number
}

/** One rail's snapshot memo, keyed by revision (or by identity without one). */
export function createRailSource(): (
  entries: UserIndexEntryView[],
  rows: number,
  revision?: number | string,
) => RailSource {
  let held: RailSource | null = null
  return (entries, rows, revision) => {
    if (revision !== undefined) {
      if (held !== null && held.revision === revision) return held
    } else if (
      held !== null &&
      held.revision === null &&
      held.entries === entries &&
      held.rows === rows
    ) {
      return held
    }
    held = { revision: revision ?? null, entries, rows }
    return held
  }
}

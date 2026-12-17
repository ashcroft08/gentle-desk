// The Updates pane's data rules (0.1.12, S2, S3, S4, S7; 0.8.1 settings-polish S6,
// S8), one test per rule: which card the pushed check calls for, what each of the
// two rows draws, that an unknown row is never "up to date" and says which read
// failed, and that only Gentle Shell offers the terminal's action - its own
// `upgrade` (S7). The pane's drawing is
// UpdatesPane.test.ts's and the rows' is UpdateRows.test.ts's.
import { describe, expect, it } from 'vitest'
import type {
  PackagesView_Serialize as PackagesView,
  UpdatesView_Serialize as UpdatesView,
} from '../contract/bindings'
import { cardOf, packagesOf, updatesDrawn } from './updates'
import { updatesCopy } from './updates-copy'

/** The card's labels in English, read through the dictionary (0.2.0, D4). */
const drawn = (view: UpdatesView | null) => cardOf(view, updatesCopy('en'))

const copy = updatesCopy('en')

function updates(over: Partial<UpdatesView> = {}): UpdatesView {
  return {
    status: 'Ready',
    desk: { current: '0.1.12', latest: '0.1.12', update_available: false },
    shell: { current: '4.8.0', latest: '4.9.2', update_available: true },

    packages: { available: false, behind: [], unknown: false, truncated: false, unchecked: false, checked: null },
    checked_ms: 1_700_000_000_000,
    ...over,
  }
}

/** The Extensions block's slice: unasked unless a test says otherwise. */
function packages(over: Partial<PackagesView> = {}): PackagesView {
  return { available: false, behind: [], unknown: false, truncated: false, unchecked: false, checked: null, ...over }
}

/** The one row a test asks about, by the key the pane draws it under. */
function row(view: UpdatesView, key: 'app' | 'shell') {
  const found = drawn(view).rows.find((each) => each.key === key)
  if (found === undefined) throw new Error(`the card draws no ${key} row`)
  return found
}

describe('the Updates card', () => {
  it('draws nothing before the check the app runs at open has answered', () => {
    const nothing = drawn(null)
    expect(nothing.checked).toBe(false)
    expect(nothing.rows).toEqual([])
    expect(nothing.checkedMs).toBeNull()

    const unknown = drawn(updates({ status: 'Unknown', checked_ms: undefined }))
    expect(unknown.checked).toBe(false)
    expect(unknown.available).toBe(false)
    expect(unknown.checkedMs).toBeNull()
  })

  it('keeps the last time it read the machine while a check is on its way', () => {
    // S8: what is being checked now does not erase what was last known, and the
    // rows of the last answer are not redrawn from a check that has not answered.
    const card = drawn(updates({ status: 'Checking' }))

    expect(card.checking).toBe(true)
    expect(card.checked).toBe(false)
    expect(card.checkedMs).toBe(1_700_000_000_000)
    expect(card.rows).toEqual([])
  })

  it('draws the two rows, each with its own version and its own action', () => {
    const card = drawn(updates())

    expect(card.rows.map((each) => each.label)).toEqual(['This app', 'Gentle Shell'])
    expect(card.rows.map((each) => each.version)).toEqual(['0.1.12', '4.8.0 \u2192 4.9.2'])
    // The app's own release is the banner's job: no button, and its row says so
    // while it is the one that is behind.
    expect(card.rows.map((each) => each.action)).toEqual([null, 'upgrade'])
    expect(row(updates(), 'app').note).toBeNull()
    const appBehind = updates({
      desk: { current: '0.1.11', latest: '0.1.12', update_available: true },
    })
    expect(row(appBehind, 'app').note).toBe(copy.appUpdatesItself)
  })

  it('names every row that is behind, and only those', () => {
    const card = drawn(updates())

    expect(card.available).toBe(true)
    expect(card.rows.filter((each) => each.behind).map((each) => each.key)).toEqual(['shell'])
  })

  it('is up to date only when every row was read and none is behind', () => {
    const card = drawn(
      updates({
        shell: { current: '4.9.2', latest: '4.9.2', update_available: false },
      }),
    )

    expect(card.checked).toBe(true)
    expect(card.available).toBe(false)
    expect(card.upToDate).toBe(true)
    expect(card.partial).toBe(false)
    expect(card.terminal).toBe(false)
  })

  it('never reads a row it could not compare as up to date', () => {
    // S8: a registry that did not answer leaves the row unknown, and the card
    // says "not checked" instead of "everything is up to date".
    const card = drawn(
      updates({
        shell: { current: '4.8.0', latest: null, update_available: null },
      }),
    )

    expect(card.available).toBe(false)
    expect(card.partial).toBe(true)
    expect(card.upToDate).toBe(false)
    // The version it runs is still shown: only the comparison is unknown.
    expect(
      row(updates({ shell: { current: '4.8.0', latest: null, update_available: null } }), 'shell')
        .version,
    ).toBe('4.8.0')
  })

  it('says which read failed on the row it failed on, and only there', () => {
    const card = drawn(
      updates({
        shell: {
          current: '4.8.0',
          latest: null,
          update_available: null,
          reason: 'Offline',
        },
      }),
    )

    expect(card.rows.map((each) => each.note)).toEqual([null, copy.rowReason('shell', 'Offline')])
    expect(card.rows[1].note).toBe(
      'Could not check the latest gentle-shell version on npm: offline.',
    )
  })

  it('draws the unknown word and its sentence for a version nobody could read', () => {
    const view = updates({
      shell: {
        current: null,
        latest: '4.9.2',
        update_available: null,
        reason: 'InstalledUnreadable',
      },
    })
    const shell = row(view, 'shell')

    expect(shell.version).toBe(copy.unknownVersion)
    expect(shell.note).toBe(copy.rowReason('shell', 'InstalledUnreadable'))
    expect(shell.behind).toBe(false)
    expect(drawn(view).partial).toBe(true)
  })

  it('offers a terminal action only on a row that is behind', () => {
    const card = drawn(updates())

    expect(card.terminal).toBe(true)
    expect(card.rows.map((each) => each.action)).toEqual([null, 'upgrade'])
  })

  it('says nothing about a terminal when only this app is behind', () => {
    const card = drawn(
      updates({
        desk: { current: '0.1.11', latest: '0.1.12', update_available: true },
        shell: { current: '4.9.2', latest: '4.9.2', update_available: false },
      }),
    )

    expect(card.available).toBe(true)
    expect(card.terminal).toBe(false)
    expect(card.rows.map((each) => each.action)).toEqual([null, null])
    expect(row(updates(), 'app').skip).toBeNull()
  })

  it('carries when the rows were last read (S8, D11)', () => {
    expect(drawn(updates()).checkedMs).toBe(1_700_000_000_000)
    expect(drawn(updates({ checked_ms: undefined })).checkedMs).toBeNull()
  })

  it("dates the one line with the newest read, the rows or pi's own check", () => {
    // packages-status T2: the packages slice carries pi's own check instant. When
    // it is NEWER than the rows' read (the RPC read just ran) the one line says
    // so; when it is older it adds nothing and the rows' instant still dates it.
    const newer = 1_700_000_120_000
    const older = 1_699_999_000_000
    const rowsNewer = drawn(updates({ packages: packages({ available: true, checked: newer }) }))
    const rowsOlder = drawn(updates({ packages: packages({ available: true, checked: older }) }))

    expect(rowsNewer.checkedMs).toBe(newer)
    expect(rowsOlder.checkedMs).toBe(1_700_000_000_000)
    // A rows read that never landed leaves pi's instant as the only one there is.
    const onlyPackages = drawn(updates({ checked_ms: undefined, packages: packages({ checked: newer }) }))
    expect(onlyPackages.checkedMs).toBe(newer)
    // Neither read has an instant: the line still says never, once.
    expect(drawn(updates({ checked_ms: undefined })).checkedMs).toBeNull()
  })

  describe('the Extensions block (packages-status S1, S3)', () => {
    it('names and counts every extension pi reports as behind', () => {
      // Only `update_available` reads as behind in Rust, so whatever reaches this
      // list is behind: the block counts it and draws each name (S1).
      expect(
        packagesOf(
          packages({
            available: true,
            behind: [{ name: 'pi-hud', current: '0.3.1' }, { name: 'pi-tools' }],
          }),
        ),
      ).toEqual({
        state: 'behind',
        count: 2,
        rows: [
          { name: 'pi-hud', version: '0.3.1' },
          { name: 'pi-tools', version: null },
        ],
        unchecked: false,
      })
    })

    it('says the extensions are up to date only when pi has checked every one', () => {
      expect(packagesOf(packages({ available: true, unchecked: false }))).toEqual({
        state: 'upToDate',
      })
    })

    it('never reads a listing pi has not checked as up to date (S6, T6)', () => {
      // `available: true` with nothing behind and one item still `unknown`: pi's
      // own check never ran in that child, so an extension that IS behind would
      // read as "al día" - the false claim this state exists to stop.
      expect(packagesOf(packages({ available: true, unchecked: true }))).toEqual({
        state: 'unchecked',
      })
    })

    it('draws the behind list AND says it is not checked yet when both hold', () => {
      // Some packages are known behind and another is still `unknown`: the list is
      // drawn, and the line under it keeps the list from reading as complete.
      expect(
        packagesOf(
          packages({
            available: true,
            unchecked: true,
            behind: [{ name: 'pi-hud', current: '0.3.1' }],
          }),
        ),
      ).toEqual({
        state: 'behind',
        count: 1,
        rows: [{ name: 'pi-hud', version: '0.3.1' }],
        unchecked: true,
      })
    })

    it('never reads a read that could not run as up to date', () => {
      // S1: a listing that did not answer says the read could not run.
      expect(packagesOf(packages({ unknown: true }))).toEqual({ state: 'unreadable' })
      // A listing that does not answer and is not marked unknown is unasked too:
      // the block never guesses which of the two it is.
      expect(packagesOf(packages())).toEqual({ state: 'unasked' })
    })

    it('is unasked when nothing asked: no chat open, or a shell without the read', () => {
      // S3, S5: the honest state, never an empty "nothing is behind".
      expect(packagesOf(null)).toEqual({ state: 'unasked' })
    })
  })

  // packages-status T6 (S6, S7): the check the user asks for answers by PUSH, and
  // the dialog's one load answered before it. The block draws the pushed slice
  // only when that one is a FINISHED check and the snapshot's is not, so a check
  // that finishes while Settings is open shows up without reopening - and a push
  // pi has not checked never overwrites what the load already knows.
  describe('the packages slice the dialog draws (S7)', () => {
    const checked = (over: Partial<PackagesView> = {}) =>
      packages({ available: true, unchecked: false, checked: 1_700_000_120_000, ...over })
    const unchecked = () => packages({ available: true, unchecked: true })

    it('keeps the snapshot when the push has nothing better', () => {
      const snapshot = updates({ packages: checked() })
      const pushed = updates({ packages: checked({ behind: [{ name: 'pi-hud' }] }) })

      // Both are finished checks: the snapshot is the dialog's own answer.
      expect(updatesDrawn(pushed, snapshot)).toBe(snapshot)
    })

    it("takes the push's packages when they are a finished check and the snapshot's are not", () => {
      const snapshot = updates({ packages: unchecked() })
      const pushed = updates({ packages: checked({ behind: [{ name: 'pi-hud', current: '0.3.1' }] }) })
      const drawn = updatesDrawn(pushed, snapshot)

      expect(drawn?.packages).toEqual(pushed.packages)
      // Only the packages move: the rows are still the snapshot's.
      expect(drawn?.shell).toEqual(snapshot.shell)
      expect(drawn?.checked_ms).toBe(snapshot.checked_ms)
    })

    it('never takes a pushed slice pi has not checked', () => {
      const snapshot = updates({ packages: unchecked() })
      const pushed = updates({ packages: unchecked() })

      expect(updatesDrawn(pushed, snapshot)).toBe(snapshot)
      const bothUnchecked = updates({ packages: packages({ available: true, unchecked: true, behind: [{ name: 'pi-hud' }] }) })
      expect(updatesDrawn(bothUnchecked, snapshot)?.packages).toEqual(snapshot.packages)
    })

    it('falls back to whichever slice there is, before the load answers', () => {
      const pushed = updates({ packages: unchecked() })
      expect(updatesDrawn(pushed, null)).toBe(pushed)
      expect(updatesDrawn(null, pushed)).toBe(pushed)
      expect(updatesDrawn(null, null)).toBeNull()
    })
  })

  describe('the one skip (D9)', () => {
    it('lives on the shell row when it is behind', () => {
      const card = drawn(updates())

      expect(card.rows.map((each) => each.skip)).toEqual([null, 'skip'])
    })

    it('offers nothing left to skip once that version is the skipped one', () => {
      // The check the user asks for reports the real state, so the row is still
      // behind and the pane keeps saying so - with the way to stop skipping.
      const card = drawn(updates({ skipped: '4.9.2' }))
      const shell = card.rows[1]

      expect(card.available).toBe(true)
      expect(shell.skip).toBe('unskip')
      expect(shell.note).toBe(copy.skippedNote('4.9.2'))
      expect(card.rows[0].skip).toBeNull()
    })

    it('offers a version newer than the skipped one as usual', () => {
      const card = drawn(updates({ skipped: '4.9.1' }))

      expect(card.rows[1].skip).toBe('skip')
      expect(card.rows[1].note).toBeNull()
    })

    it('reads the skip as a version, and a skip it cannot read hides nothing', () => {
      // The same version spelled with leading zeros is still the skipped one.
      expect(drawn(updates({ skipped: '04.09.2' })).rows[1].skip).toBe('unskip')

      const unreadable = drawn(updates({ skipped: 'latest' }))
      expect(unreadable.rows[1].skip).toBe('skip')
      expect(unreadable.rows[1].note).toBeNull()
    })
  })
})

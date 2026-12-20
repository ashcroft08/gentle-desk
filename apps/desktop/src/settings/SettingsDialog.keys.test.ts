// The Settings dialog's own keys and focus (settings-dialog L4): the rail is one
// vertical tablist with a single tab stop, the arrows walk it and wrap, Home and
// End jump to the ends, and the dialog closes from Escape, its Close button and
// the backdrop without sending anything. What each pane draws is
// SettingsDialog.test.ts's.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, within } from '@testing-library/svelte'
import { intents, openSettings, pane, rail } from '../test-support/settings'
import { resetTauriMock } from '../test-support/tauri-mock'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The words this file keys on, quoted so a change of copy is a change here. */
const GENERAL = 'General'
const APPEARANCE = 'Appearance'
const ABOUT = 'About'
/** The Updates hint, drawn by the section after Appearance now. */
const UPDATES_HINT = 'What this machine runs, and whether something newer is out.'

// The testing library only cleans up on its own with vitest globals on.
afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
})

describe('the Settings dialog keys', () => {
  it('walks the rail with the arrow keys and Home and End, one tab stop', async () => {
    const dialog = await openSettings()

    // Only the selected entry takes the tab: the rest are reached by key.
    // Eight entries since General opens the rail (general S1), the phone's
    // section joined it (phone-access T1b), Usage moved to the chat header
    // (header-usage S1) and the Shell home section was removed (gentle-shell-only T1).
    expect(rail(dialog).map((entry) => entry.getAttribute('tabindex'))).toEqual([
      '0',
      '-1',
      '-1',
      '-1',
      '-1',
      '-1',
      '-1',
      '-1',
      '-1',
      '-1',
      '-1',
      '-1',
    ])

    // The dialog opens on General (S1), and the arrows walk from there.
    await fireEvent.keyDown(within(dialog).getByRole('tab', { name: GENERAL }), {
      key: 'ArrowDown',
    })
    expect(within(dialog).getByRole('tab', { name: APPEARANCE }).getAttribute('aria-selected')).toBe(
      'true',
    )
    expect(document.activeElement).toBe(within(dialog).getByRole('tab', { name: APPEARANCE }))

    // Terminal and Files sit between Appearance and Updates (settings-improvements T2).
    await fireEvent.keyDown(within(dialog).getByRole('tab', { name: APPEARANCE }), {
      key: 'ArrowDown',
    })
    await fireEvent.keyDown(within(dialog).getByRole('tab', { name: 'Terminal' }), {
      key: 'ArrowDown',
    })
    await fireEvent.keyDown(within(dialog).getByRole('tab', { name: 'Files and editor' }), {
      key: 'ArrowDown',
    })
    expect(within(dialog).getByRole('tab', { name: 'Updates' }).getAttribute('aria-selected')).toBe(
      'true',
    )
    expect(document.activeElement).toBe(within(dialog).getByRole('tab', { name: 'Updates' }))
    expect(within(pane(dialog)).getByText(UPDATES_HINT)).toBeTruthy()

    await fireEvent.keyDown(within(dialog).getByRole('tab', { name: 'Updates' }), { key: 'End' })
    expect(within(dialog).getByRole('tab', { name: ABOUT }).getAttribute('aria-selected')).toBe(
      'true',
    )

    await fireEvent.keyDown(within(dialog).getByRole('tab', { name: ABOUT }), { key: 'Home' })
    expect(within(dialog).getByRole('tab', { name: GENERAL }).getAttribute('aria-selected')).toBe(
      'true',
    )

    // The rail wraps at both ends, as the chat header's tablist does.
    await fireEvent.keyDown(within(dialog).getByRole('tab', { name: GENERAL }), {
      key: 'ArrowUp',
    })
    expect(within(dialog).getByRole('tab', { name: ABOUT }).getAttribute('aria-selected')).toBe(
      'true',
    )
  })

  it('closes on Escape and sends nothing: the sections keep their own paths', async () => {
    const dialog = await openSettings()

    await fireEvent.keyDown(document.body, { key: 'Escape' })

    await vi.waitFor(() => expect(dialog.isConnected).toBe(false))
    expect(intents()).toEqual([])
  })

  it('closes from its Close button and sends nothing', async () => {
    const dialog = await openSettings()

    await fireEvent.click(within(dialog).getByRole('button', { name: 'Close' }))

    await vi.waitFor(() => expect(dialog.isConnected).toBe(false))
    expect(intents()).toEqual([])
  })

  // The maintainer's rule: a press outside must NOT throw the dialog away -
  // closing is the Close button's job (and Escape's, for the keyboard).
  it('stays open when the pointer lands on the backdrop', async () => {
    const dialog = await openSettings()

    const overlay = document.querySelector('.ovl')
    expect(overlay).toBeTruthy()
    // jsdom has no PointerEvent, so the press is a MouseEvent carrying the
    // coordinates the primitive checks: a backdrop press lands far from the
    // dialog's own box (WhatsNewDialog.test.ts does the same).
    const backdrop = new MouseEvent('pointerdown', {
      bubbles: true,
      cancelable: true,
      clientX: 500,
      clientY: 500,
    })
    await fireEvent(overlay as HTMLElement, backdrop)

    await new Promise((resolve) => setTimeout(resolve, 60))
    expect(dialog.isConnected).toBe(true)
    expect(intents()).toEqual([])
  })

  it('starts the focus on the selected rail entry and keeps it in the dialog', async () => {
    const dialog = await openSettings()
    // The card opens on General (0.9.0 general S1), so that entry holds the focus.
    const entry = within(dialog).getByRole('tab', { name: GENERAL })
    await vi.waitFor(() => expect(document.activeElement).toBe(entry))

    const close = within(dialog).getByRole('button', { name: 'Close' })
    close.focus()
    await fireEvent.keyDown(close, { key: 'Tab' })

    // The card's first control is the search field the rail gained above it, so
    // the trap loops back to that one; the rule is that the focus never leaves
    // the card. Opening still starts on the rail entry, above.
    expect(document.activeElement).toBe(within(dialog).getByRole('searchbox'))
    expect(dialog.contains(document.activeElement)).toBe(true)
  })
})

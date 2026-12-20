// The control-level Settings search (settings-improvements S2): a query draws
// "Section › Control" rows beside the rail, and a pick empties the field, opens
// that section and lands the focus on the control itself.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, within } from '@testing-library/svelte'
import { openSettings } from '../test-support/settings'
import { resetTauriMock } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
})

function field(dialog: HTMLElement): HTMLInputElement {
  return within(dialog).getByRole('searchbox') as HTMLInputElement
}

describe('the Settings control search', () => {
  it('draws a control result beside the section matches', async () => {
    const dialog = await openSettings()
    await fireEvent.input(field(dialog), { target: { value: 'terminal font' } })

    // The section still matches, and the control is a row of its own.
    expect(within(dialog).getByRole('tab', { name: 'Terminal' })).toBeTruthy()
    expect(
      within(dialog).getByRole('button', { name: 'Terminal › Terminal font size' }),
    ).toBeTruthy()
    expect(within(dialog).getByRole('group', { name: 'Matching settings' })).toBeTruthy()
  })

  it('opens the section and focuses the control the user picks', async () => {
    const dialog = await openSettings()
    await fireEvent.input(field(dialog), { target: { value: 'terminal font' } })

    await fireEvent.click(
      within(dialog).getByRole('button', { name: 'Terminal › Terminal font size' }),
    )

    expect(field(dialog).value).toBe('')
    expect(
      within(dialog).getByRole('tab', { name: 'Terminal' }).getAttribute('aria-selected'),
    ).toBe('true')
    const target = document.getElementById('settings-control-terminal-font')
    expect(target).not.toBeNull()
    expect(document.activeElement).toBe(target)
  })

  it('answers a Spanish query while the dialog draws English', async () => {
    const dialog = await openSettings()
    await fireEvent.input(field(dialog), { target: { value: 'sonido de fallo' } })

    expect(
      within(dialog).getByRole('button', { name: 'Notifications › Failure sound' }),
    ).toBeTruthy()
  })
})

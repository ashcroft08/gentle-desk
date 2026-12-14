// A Settings dialog DRAWN from its dictionary (0.2.0, S2, S3): choosing Español
// redraws every word the dialog owns in the same tick the language changes - no
// push, no restart (S2) - while the version NUMBER the bridge sent keeps arriving
// exactly as it was written (D7).
//
// The English words are asserted literally: they are what the dialog has drawn
// since settings-dialog L4, so a change of copy is a change here. The two columns
// themselves are pinned in `copy.test.ts`.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { openSettings, pane, pick, rail } from '../test-support/settings'
import { resetTauriMock } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import type { UpdatesView_Serialize as UpdatesView } from '../contract/bindings'
import { RAIL_NOTE_ID } from './sections'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The rail's words, in the order the dialog draws them. General opens it
 * (0.9.0 general S1) and is spelled the same in both columns (its G4 table). */
const RAIL_EN = [
  'General',
  'Appearance',
  'Shell home',
  'Updates',
  'Account',
  'Usage',
  'Language',
  'Notifications',
  'Phone',
  'About',
]
const RAIL_ES = [
  'General',
  'Apariencia',
  'Home del shell',
  'Actualizaciones',
  'Cuenta',
  'Uso',
  'Idioma',
  'Notificaciones',
  'Celular',
  'Acerca de',
]

/** The General pane's own hint: the line the dialog opens on (S1). */
const GENERAL_HINT_EN = 'What this app needs on the machine, and how to fix what is missing.'
const GENERAL_HINT_ES = 'Lo que esta app necesita en la máquina, y cómo se arregla lo que falta.'

/** The two-home line, drawn by the section that holds the choice. */
const EXPLAIN_EN =
  'My pi uses the pi installation already on the machine: sign-ins, local models and chats appear in the terminal. Separate creates a clean space at ~/.gentle-shell/agent and touches nothing else.'
const EXPLAIN_ES =
  'Mi pi usa la instalación de pi que ya está en la máquina: los inicios de sesión, los modelos locales y los chats aparecen en la terminal. Separado crea un espacio limpio en ~/.gentle-shell/agent y no toca nada más.'

/**
 * The rail's update dot, in words (packages-status S8): the "Actualizaciones"
 * entry's DESCRIPTION, one phrase per language, while Gentle Shell is behind.
 * The entry's own NAME is not part of this: it stays its word (pinned above).
 */
const WAITING_EN = 'An update is available'
const WAITING_ES = 'Hay una actualización disponible'

/**
 * The pushed check with Gentle Shell behind: what the rail's dot reads. The
 * dialog draws its LIVE updates, so this arrives through the push.
 */
function shellBehind(): UpdatesView {
  return {
    status: 'Ready',
    desk: { current: '0.1.12', latest: '0.1.12', update_available: false },
    pi: { current: '1.5.2', latest: '1.5.2', update_available: false },
    shell: { current: '4.8.0', latest: '5.0.0', update_available: true },
    packages: { available: true, behind: [], unknown: false, unchecked: false, truncated: false, checked: null },
  }
}

// The testing library only cleans up on its own with vitest globals on.
afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
})

/** The dialog's title, the rail's name and each entry's word, as they read now. */
function words(dialog: HTMLElement): { title: string; railName: string | null; rail: string[] } {
  return {
    title: within(dialog).getByRole('heading', { level: 2 }).textContent?.trim() ?? '',
    railName: within(dialog).getByRole('tablist').getAttribute('aria-label'),
    rail: rail(dialog).map((entry) => entry.textContent?.trim() ?? ''),
  }
}

describe('a drawn Settings dialog', () => {
  it('flips its title, its rail name and every rail entry in the same tick', async () => {
    setLanguage('en')
    const dialog = await openSettings()

    expect(words(dialog)).toEqual({
      title: 'Settings',
      railName: 'Settings sections',
      rail: RAIL_EN,
    })
    expect(within(pane(dialog)).getByRole('heading', { level: 3 }).textContent).toBe('General')
    expect(within(pane(dialog)).getByText(GENERAL_HINT_EN)).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Close' })).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(words(dialog)).toEqual({
      title: 'Ajustes',
      railName: 'Secciones de ajustes',
      rail: RAIL_ES,
    })
    expect(within(pane(dialog)).getByRole('heading', { level: 3 }).textContent).toBe('General')
    expect(within(pane(dialog)).getByText(GENERAL_HINT_ES)).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Cerrar' })).toBeTruthy()

    setLanguage('en')
  })

  it('flips the two-home explanation while the home names it draws stay the shell own', async () => {
    setLanguage('en')
    const dialog = await openSettings({ choice: 'link' })
    await pick(dialog, 'Shell home')
    expect(within(pane(dialog)).getByText(EXPLAIN_EN)).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(within(pane(dialog)).getByText(EXPLAIN_ES)).toBeTruthy()
    // The control under it is the home setting's own (sidebar/home-copy.ts), which
    // flips with the same language: one word, one owner.
    expect(within(pane(dialog)).getByRole('button', { name: 'Mi pi' })).toBeTruthy()

    setLanguage('en')
  })

  it('flips the About line and never renames the version the bridge sent', async () => {
    setLanguage('en')
    const dialog = await openSettings({}, '0.1.9')
    await pick(dialog, 'About')
    expect(within(pane(dialog)).getByText('Version 0.1.9')).toBeTruthy()
    // S9: the repository row's NAME is a word of this app, so it flips.
    expect(within(pane(dialog)).getByText('Repository')).toBeTruthy()

    setLanguage('es')
    await tick()

    await pick(dialog, 'Acerca de')
    expect(pane(dialog).textContent).toContain('Gentle Shell Desktop')
    expect(within(pane(dialog)).getByText('Versión 0.1.9')).toBeTruthy()
    expect(within(pane(dialog)).getByText('Repositorio')).toBeTruthy()
    // D7: the number is the bridge's, so it reads the same in both languages,
    // and so is the address behind the link.
    expect(pane(dialog).textContent).toContain('0.1.9')
    expect(pane(dialog).textContent).toContain('github.com/ashcroft08/gentle-desk')

    setLanguage('en')
  })

  it('says it does not know the version in the language of the dialog', async () => {
    setLanguage('en')
    const dialog = await openSettings({}, null)
    await pick(dialog, 'About')
    expect(within(pane(dialog)).getByText('Version unknown')).toBeTruthy()

    setLanguage('es')
    await tick()

    await pick(dialog, 'Acerca de')
    expect(within(pane(dialog)).getByText('Versión desconocida')).toBeTruthy()

    setLanguage('en')
  })

  it('says the rail update in the language of the dialog, never renaming the entry', async () => {
    setLanguage('en')
    const dialog = await openSettings({}, '0.1.9', { updates: shellBehind() })

    // The entry is found by its own name in each language (pinned in RAIL_EN and
    // RAIL_ES above): the promise rides beside it as the description the entry
    // points at, in a hidden line that adds no word to that name.
    const english = within(dialog).getByRole('tab', { name: 'Updates' })
    expect(english.getAttribute('aria-describedby')).toBe(RAIL_NOTE_ID)
    expect(dialog.querySelector(`#${RAIL_NOTE_ID}`)?.textContent).toBe(WAITING_EN)
    expect(english.querySelector('.dot')).not.toBeNull()

    setLanguage('es')
    await tick()

    const spanish = within(dialog).getByRole('tab', { name: 'Actualizaciones' })
    expect(spanish.getAttribute('aria-describedby')).toBe(RAIL_NOTE_ID)
    expect(dialog.querySelector(`#${RAIL_NOTE_ID}`)?.textContent).toBe(WAITING_ES)
    // The mark itself does not blink out with the flip: only its words changed.
    expect(spanish.querySelector('.dot')).not.toBeNull()
    expect(spanish.textContent?.trim()).toBe('Actualizaciones')

    setLanguage('en')
  })

  it('keeps the language choice itself out of the flip, and sends the one intent', async () => {
    setLanguage('en')
    const dialog = await openSettings()
    await pick(dialog, 'Language')

    await fireEvent.click(within(pane(dialog)).getByRole('radio', { name: 'Español' }))

    // Every word the dialog owns is Spanish already, in the tick of the choice.
    expect(rail(dialog).map((entry) => entry.textContent?.trim())).toEqual(RAIL_ES)
    expect(within(pane(dialog)).getByRole('heading', { level: 3 }).textContent).toBe('Idioma')
    // A language's own name is never translated: each choice keeps its own.
    expect(
      within(pane(dialog))
        .getAllByRole('radio')
        .map((choice) => choice.textContent?.trim()),
    ).toEqual(['English', 'Español'])

    await fireEvent.click(within(pane(dialog)).getByRole('radio', { name: 'English' }))
    expect(rail(dialog).map((entry) => entry.textContent?.trim())).toEqual(RAIL_EN)
  })
})

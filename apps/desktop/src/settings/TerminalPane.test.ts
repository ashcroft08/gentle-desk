// The Terminal section (settings-improvements T2): each control sends the WHOLE
// preference set, so no field is left behind, and Reset asks for the defaults.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { TerminalPrefsView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { handlerArgs, resetTauriMock } from '../test-support/tauri-mock'
import { DEFAULT_TERMINAL_PREFS } from './prefs'
import TerminalPane from './TerminalPane.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The intents the pane sent, oldest first (the harness's own setLanguage aside). */
function intents(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent)
    .filter((intent) => (intent as { type: string }).type !== 'SetLanguage')
}

const PREFS: TerminalPrefsView = {
  shell: 'auto',
  font_size: 13,
  scrollback: 1000,
  cursor_blink: true,
  cursor_style: 'block',
  right_click: 'smart',
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
})

describe('the Terminal settings pane', () => {
  it('sends the full preference set when the shell changes', async () => {
    render(TerminalPane, { props: { prefs: PREFS } })

    await fireEvent.click(screen.getByRole('radio', { name: 'PowerShell 7' }))

    expect(intents()).toEqual([
      { type: 'SetTerminalPrefs', data: { prefs: { ...PREFS, shell: 'pwsh' } } },
    ])
  })

  it('steps the font size inside 10..24 and sends every field', async () => {
    render(TerminalPane, { props: { prefs: PREFS } })

    await fireEvent.click(screen.getByRole('button', { name: 'Increase font size' }))
    expect(intents()[0]).toEqual({
      type: 'SetTerminalPrefs',
      data: { prefs: { ...PREFS, font_size: 14 } },
    })

    cleanup()
    render(TerminalPane, { props: { prefs: { ...PREFS, font_size: 24 } } })
    expect(
      (screen.getByRole('button', { name: 'Increase font size' }) as HTMLButtonElement).disabled,
    ).toBe(true)
  })

  it('changes scrollback, cursor blink, cursor style and right click', async () => {
    render(TerminalPane, { props: { prefs: PREFS } })

    await fireEvent.change(screen.getByLabelText('Scrollback'), { target: { value: '5000' } })
    await fireEvent.click(screen.getByRole('switch', { name: 'Blinking cursor' }))
    await fireEvent.click(screen.getByRole('radio', { name: 'Bar' }))
    await fireEvent.click(screen.getByRole('radio', { name: 'Paste' }))

    expect(intents()).toEqual([
      { type: 'SetTerminalPrefs', data: { prefs: { ...PREFS, scrollback: 5000 } } },
      { type: 'SetTerminalPrefs', data: { prefs: { ...PREFS, cursor_blink: false } } },
      { type: 'SetTerminalPrefs', data: { prefs: { ...PREFS, cursor_style: 'bar' } } },
      { type: 'SetTerminalPrefs', data: { prefs: { ...PREFS, right_click: 'paste' } } },
    ])
  })

  it('asks for the defaults from Reset', async () => {
    render(TerminalPane, { props: { prefs: { ...PREFS, shell: 'cmd' } } })
    const reset = screen.getByRole('button', { name: 'Reset section' })
    const first = screen.getByRole('radio', { name: 'Auto' })
    expect(reset.closest('.prefs-bar')).not.toBeNull()
    expect(reset.compareDocumentPosition(first) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()

    await fireEvent.click(reset)

    expect(intents()).toEqual([{ type: 'ResetTerminalPrefs' }])
  })

  it('draws its controls in Spanish in the same tick', async () => {
    render(TerminalPane, { props: { prefs: DEFAULT_TERMINAL_PREFS } })
    setLanguage('es')
    await tick()

    expect(screen.getByRole('radio', { name: 'Automático' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Restablecer sección' })).toBeTruthy()
    setLanguage('en')
  })
})

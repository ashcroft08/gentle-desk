// The Files and editor section (settings-improvements T2): the markdown view, the
// editor font, the tab size, word wrap and the large-file threshold, each sending
// the WHOLE preference set, and Reset asking for the defaults.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { EditorPrefsView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { handlerArgs, resetTauriMock } from '../test-support/tauri-mock'
import FilesPane from './FilesPane.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

function intents(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent)
    .filter((intent) => (intent as { type: string }).type !== 'SetLanguage')
}

const PREFS: EditorPrefsView = {
  markdown_view: 'preview',
  font_size: 13,
  tab_size: 2,
  word_wrap: false,
  highlight_limit_kb: 200,
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
})

describe('the Files and editor settings pane', () => {
  it('sends the full preference set when the markdown view changes', async () => {
    render(FilesPane, { props: { prefs: PREFS } })

    await fireEvent.click(screen.getByRole('radio', { name: 'Edit' }))

    expect(intents()).toEqual([
      { type: 'SetEditorPrefs', data: { prefs: { ...PREFS, markdown_view: 'edit' } } },
    ])
  })

  it('steps the editor font inside 10..24', async () => {
    render(FilesPane, { props: { prefs: PREFS } })

    await fireEvent.click(screen.getByRole('button', { name: 'Increase font size' }))

    expect(intents()[0]).toEqual({
      type: 'SetEditorPrefs',
      data: { prefs: { ...PREFS, font_size: 14 } },
    })
  })

  it('changes tab size, word wrap and the highlight limit', async () => {
    render(FilesPane, { props: { prefs: PREFS } })

    await fireEvent.change(screen.getByLabelText('Tab size'), { target: { value: '4' } })
    await fireEvent.click(screen.getByRole('switch', { name: 'Word wrap' }))
    await fireEvent.change(screen.getByLabelText('Large-file highlight limit'), {
      target: { value: '512' },
    })

    expect(intents()).toEqual([
      { type: 'SetEditorPrefs', data: { prefs: { ...PREFS, tab_size: 4 } } },
      { type: 'SetEditorPrefs', data: { prefs: { ...PREFS, word_wrap: true } } },
      { type: 'SetEditorPrefs', data: { prefs: { ...PREFS, highlight_limit_kb: 512 } } },
    ])
  })

  it('asks for the defaults from Reset and draws Spanish', async () => {
    render(FilesPane, { props: { prefs: PREFS } })
    const reset = screen.getByRole('button', { name: 'Reset section' })
    const first = screen.getByRole('radio', { name: 'Edit' })
    expect(reset.closest('.prefs-bar')).not.toBeNull()
    expect(reset.compareDocumentPosition(first) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    await fireEvent.click(reset)
    expect(intents()).toEqual([{ type: 'ResetEditorPrefs' }])

    setLanguage('es')
    await tick()
    expect(screen.getByRole('button', { name: 'Restablecer sección' })).toBeTruthy()
    setLanguage('en')
  })
})

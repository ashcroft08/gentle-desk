// The header's Usage view (header-usage S1): the usage pane moved out of
// Settings into the chat's main view. It owns its own one read of
// `settings_snapshot`, starts it only while the view is active, and offers the
// same quota rows and "Check again" the Settings section used to.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import type {
  SettingsSnapshot_Serialize as SettingsSnapshot,
  UsageView_Serialize as UsageView,
} from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { snapshotOf } from '../test-support/settings'
import { deferred, handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { usageCopy } from './usage-copy'
import UsageViewComponent from './UsageView.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The usage slice the sources answered, overridable share by share. */
function installed(percent = 4.677): UsageView {
  return {
    status: { type: 'Installed' },
    providers: [
      {
        provider: 'commandcode',
        status: 'Ok',
        plan: 'individual goat',
        error: null,
        limits: [
          {
            name: 'command code',
            limit_reached: false,
            windows: [{ label: '5h', used_percent: percent, resets_in: 'resets in 2h' }],
          },
        ],
      },
    ],
  }
}

/** The one read's answer carrying `usage`. */
function answered(usage: UsageView): SettingsSnapshot {
  return snapshotOf(viewState({ usage }))
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
})

describe('the header Usage view (S1)', () => {
  it('reads the usage sources while active and draws the heading and quota rows', async () => {
    setHandler('settings_snapshot', () => answered(installed()))
    const { container } = render(UsageViewComponent, { props: { active: true } })

    expect(screen.getByRole('heading', { name: 'Usage' })).toBeTruthy()
    expect(container.querySelector('.settings-pane')).toBeTruthy()
    await waitFor(() => expect(screen.getByText('commandcode')).toBeTruthy())

    expect(handlerArgs('settings_snapshot')).toHaveLength(1)
    expect(screen.getByText('Plan: individual goat')).toBeTruthy()
    expect(screen.getByText('5h')).toBeTruthy()
    expect(screen.getByText('5%')).toBeTruthy()
    expect(screen.getByText('resets in 2h')).toBeTruthy()
  })

  it('reads nothing while the view is not active', async () => {
    setHandler('settings_snapshot', () => answered(installed()))
    render(UsageViewComponent, { props: { active: false } })

    await new Promise((resolve) => setTimeout(resolve, 0))

    expect(handlerArgs('settings_snapshot')).toHaveLength(0)
  })

  it('asks for another read on Check again and draws the new reading', async () => {
    setHandler('settings_snapshot', () => answered(installed()))
    render(UsageViewComponent, { props: { active: true } })
    const again = await waitFor(() => screen.getByRole('button', { name: 'Check again' }))
    expect(handlerArgs('settings_snapshot')).toHaveLength(1)

    const held = deferred<SettingsSnapshot>()
    setHandler('settings_snapshot', () => held.promise)
    await fireEvent.click(again)

    await waitFor(() => expect(handlerArgs('settings_snapshot')).toHaveLength(2))
    expect(screen.getByText(usageCopy('en').reading)).toBeTruthy()
    held.resolve(answered(installed(42)))
    await waitFor(() => expect(screen.getByText('42%')).toBeTruthy())
  })

  it('draws its heading in the language the app holds', async () => {
    setLanguage('es')
    render(UsageViewComponent, { props: { active: false } })

    expect(screen.getByRole('heading', { name: 'Uso' })).toBeTruthy()
    setLanguage('en')
  })
})

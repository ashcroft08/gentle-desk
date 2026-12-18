// The header's Usage view (header-usage S1): the usage pane moved out of
// Settings into the chat's main view. It owns its own read of the dedicated
// `usage_snapshot` command - never `settings_snapshot` - starts it only while
// the view is active, and offers the same quota rows and "Check again" the
// Settings section used to.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import type { UsageView_Serialize as UsageView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { deferred, handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ViewSurfaces from '../dialogs/ViewSurfaces.svelte'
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

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
})

describe('the header Usage view (S1)', () => {
  it('reads the usage sources while active and draws the heading and quota rows', async () => {
    setHandler('usage_snapshot', () => installed())
    const { container } = render(UsageViewComponent, { props: { active: true } })

    expect(screen.getByRole('heading', { name: 'Usage' })).toBeTruthy()
    expect(container.querySelector('.settings-pane')).toBeTruthy()
    await waitFor(() => expect(screen.getByText('commandcode')).toBeTruthy())

    expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }])
    expect(handlerArgs('settings_snapshot')).toHaveLength(0)
    expect(screen.getByText('individual goat')).toBeTruthy()
    expect(screen.getByText('5 h')).toBeTruthy()
    expect(screen.getByText('5%')).toBeTruthy()
    expect(screen.getByText(/resets in 2h/)).toBeTruthy()
  })

  it('reads nothing while the view is not active', async () => {
    setHandler('usage_snapshot', () => installed())
    render(UsageViewComponent, { props: { active: false } })

    await new Promise((resolve) => setTimeout(resolve, 0))

    expect(handlerArgs('usage_snapshot')).toHaveLength(0)
    expect(handlerArgs('settings_snapshot')).toHaveLength(0)
  })

  it('shows the reading line on the first pending read, then the answer', async () => {
    const held = deferred<UsageView>()
    setHandler('usage_snapshot', () => held.promise)
    render(UsageViewComponent, { props: { active: true } })

    await waitFor(() => expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }]))
    expect(screen.getByText(usageCopy('en').reading)).toBeTruthy()

    held.resolve(installed(42))
    await waitFor(() => expect(screen.getByText('42%')).toBeTruthy())
  })

  it('asks for a forced read on Check again and draws the new reading', async () => {
    setHandler('usage_snapshot', () => installed())
    render(UsageViewComponent, { props: { active: true } })
    const again = await waitFor(() => screen.getByRole('button', { name: 'Check again' }))
    expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }])

    const held = deferred<UsageView>()
    setHandler('usage_snapshot', () => held.promise)
    await fireEvent.click(again)

    await waitFor(() =>
      expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }, { force: true }]),
    )
    expect(screen.getByText(usageCopy('en').reading)).toBeTruthy()
    held.resolve(installed(42))
    await waitFor(() => expect(screen.getByText('42%')).toBeTruthy())
    expect(handlerArgs('settings_snapshot')).toHaveLength(0)
  })

  it('keeps the previous reading when Check again is rejected and stops busy', async () => {
    setHandler('usage_snapshot', () => installed(42))
    render(UsageViewComponent, { props: { active: true } })
    const again = await waitFor(() => screen.getByRole('button', { name: 'Check again' }))
    expect(screen.getByText('42%')).toBeTruthy()

    setHandler('usage_snapshot', () => Promise.reject(new Error('the read refused')))
    await fireEvent.click(again)

    await waitFor(() => expect(handlerArgs('usage_snapshot')).toHaveLength(2))
    await waitFor(() => expect(screen.queryByText(usageCopy('en').reading)).toBeNull())
    expect(screen.getByText('42%')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Check again' })).toBeTruthy()
    expect(handlerArgs('settings_snapshot')).toHaveLength(0)
  })

  it('can hide its own heading when a modal title names it (modals-views T1)', () => {
    render(UsageViewComponent, { props: { active: false, heading: false } })

    expect(screen.queryByRole('heading', { name: 'Usage' })).toBeNull()
  })

  it('draws its heading in the language the app holds', async () => {
    setLanguage('es')
    render(UsageViewComponent, { props: { active: false } })

    expect(screen.getByRole('heading', { name: 'Uso' })).toBeTruthy()
    setLanguage('en')
  })
})

describe('the Usage modal header (Límites de uso)', () => {
  it('shows the title, the muted Now beside it, the refresh action and the modal close', async () => {
    setLanguage('en')
    setHandler('usage_snapshot', () => installed())
    render(ViewSurfaces, { props: { usageOpen: true } })

    const dialog = await waitFor(() => screen.getByRole('dialog', { name: 'Usage' }))
    expect(within(dialog).getByText('Usage limits')).toBeTruthy()
    expect(within(dialog).getByText('Now')).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Refresh' })).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Close' })).toBeTruthy()
    await waitFor(() => expect(within(dialog).getByText('commandcode')).toBeTruthy())
  })

  it('asks for a fresh read when the header refresh button is pressed', async () => {
    setLanguage('en')
    setHandler('usage_snapshot', () => installed())
    render(ViewSurfaces, { props: { usageOpen: true } })
    const refresh = await waitFor(() => screen.getByRole('button', { name: 'Refresh' }))
    expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }])

    const held = deferred<UsageView>()
    setHandler('usage_snapshot', () => held.promise)
    await fireEvent.click(refresh)

    await waitFor(() =>
      expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }, { force: true }]),
    )
    expect(screen.getByText(usageCopy('en').reading)).toBeTruthy()
    held.resolve(installed(42))
    await waitFor(() => expect(screen.getByText('42%')).toBeTruthy())
  })

  it('draws the header in Spanish, keeping the gauge button tooltip as Uso', async () => {
    setLanguage('es')
    setHandler('usage_snapshot', () => installed())
    render(ViewSurfaces, { props: { usageOpen: true } })

    const dialog = await waitFor(() => screen.getByRole('dialog', { name: 'Uso' }))
    expect(within(dialog).getByText('Límites de uso')).toBeTruthy()
    expect(within(dialog).getByText('Ahora')).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Actualizar' })).toBeTruthy()
    await waitFor(() => expect(within(dialog).getByText('commandcode')).toBeTruthy())
    expect(within(dialog).getByText(/reinicia en 2h/)).toBeTruthy()
    setLanguage('en')
  })
})

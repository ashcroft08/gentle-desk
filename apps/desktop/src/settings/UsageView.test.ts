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
import USAGE_VIEW_RAW from './UsageView.svelte?raw'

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
    await waitFor(() => expect(screen.getByText('Command Code')).toBeTruthy())

    expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }])
    expect(handlerArgs('settings_snapshot')).toHaveLength(0)
    expect(screen.getByText('individual goat')).toBeTruthy()
    expect(screen.getByText('5 h')).toBeTruthy()
    expect(screen.getByText('5%')).toBeTruthy()
    expect(screen.getByText(/resets in 2h/)).toBeTruthy()
    // The data state has no bottom Check again button or sources note: the
    // modal's header refresh is its only refresh control.
    expect(screen.queryByRole('button', { name: 'Check again' })).toBeNull()
    expect(screen.queryByText(/These numbers come from/)).toBeNull()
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

  it('asks for a forced read from Check again in a state that keeps it and draws the new reading', async () => {
    setHandler('usage_snapshot', () => ({ status: { type: 'Unreadable', data: 'permission denied' }, providers: [] }))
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
  it('shows the emphasized title, the refresh action and the modal close, with no muted Now', async () => {
    setLanguage('en')
    setHandler('usage_snapshot', () => installed())
    render(ViewSurfaces, { props: { usageOpen: true } })

    const dialog = await waitFor(() => screen.getByRole('dialog', { name: 'Usage' }))
    expect(within(dialog).getByText('Usage limits')).toBeTruthy()
    expect(within(dialog).queryByText('Now')).toBeNull()
    expect(dialog.querySelector('.vm-sub')).toBeNull()
    expect(dialog.querySelector('.vm-head.title-large')).toBeTruthy()
    expect(dialog.classList.contains('fit')).toBe(true)
    expect(within(dialog).getByRole('button', { name: 'Refresh' })).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Close' })).toBeTruthy()
    await waitFor(() => expect(within(dialog).getByText('Command Code')).toBeTruthy())
  })

  it('keeps the previous reading when the header refresh is rejected and stops busy', async () => {
    setLanguage('en')
    setHandler('usage_snapshot', () => installed(42))
    render(ViewSurfaces, { props: { usageOpen: true } })
    const refresh = await waitFor(() => screen.getByRole('button', { name: 'Refresh' }))
    await waitFor(() => expect(screen.getByText('42%')).toBeTruthy())
    expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }])

    setHandler('usage_snapshot', () => Promise.reject(new Error('the read refused')))
    await fireEvent.click(refresh)

    await waitFor(() => expect(handlerArgs('usage_snapshot')).toHaveLength(2))
    await waitFor(() => expect(screen.queryByText(usageCopy('en').reading)).toBeNull())
    expect(screen.getByText('42%')).toBeTruthy()
    await waitFor(() => expect(screen.getByRole('button', { name: 'Refresh' })).toBeTruthy())
    expect(handlerArgs('settings_snapshot')).toHaveLength(0)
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
    expect(within(dialog).queryByText('Ahora')).toBeNull()
    expect(within(dialog).getByRole('button', { name: 'Actualizar' })).toBeTruthy()
    await waitFor(() => expect(within(dialog).getByText('Command Code')).toBeTruthy())
    expect(within(dialog).getByText(/reinicia en 2h/)).toBeTruthy()
    setLanguage('en')
  })

  it('keeps the Profile modal header plain and its fixed height', async () => {
    setLanguage('en')
    render(ViewSurfaces, { props: { profileOpen: true } })

    const dialog = await waitFor(() => screen.getByRole('dialog', { name: 'Profile' }))
    expect(within(dialog).getByRole('heading', { name: 'Profile' })).toBeTruthy()
    expect(dialog.classList.contains('fit')).toBe(false)
    expect(dialog.querySelector('.vm-head.title-large')).toBeNull()
    expect(dialog.querySelector('.vm-sub')).toBeNull()
  })

  // The Usage modal shares the Settings pane's class, so its own scoped padding
  // must keep winning over the global `.settings-pane` padding.
  it('keeps its own scoped pane padding over the shared settings-pane rule', () => {
    expect(USAGE_VIEW_RAW).toMatch(/\.usage-view\s*\{[^}]*padding:\s*16px 24px 24px\s*;/)
  })
})

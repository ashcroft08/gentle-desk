// A Usage pane DRAWN from its dictionary (0.2.0, S3; Límites de uso): choosing
// Español redraws every word the pane owns in the same tick the language changes
// - no push, no restart (S2) - while the provider brand names, the plan names,
// the shares and the wait itself keep arriving exactly as they were written (D7).
// The window labels and countdown wording the pane owns flip with the dictionary.
//
// The English words are asserted literally. The two columns themselves are
// pinned in `usage-copy.test.ts`.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { UsageView_Serialize as UsageView } from '../contract/bindings'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import UsagePane from './UsagePane.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The shell's own readings: a provider id, a plan, a share, a wait (D7). */
const PROVIDER = 'commandcode'
const PROVIDER_NAME = 'Command Code'
const PLAN = 'Individual'
const SHARE = '5%'
const WAIT = '4h'

// The testing library only cleans up on its own with vitest globals on.
afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setHandler('open_terminal', () => null)
})

/** A not-reached commandcode card next to a reached gemini card. */
function installed(): UsageView {
  return {
    status: { type: 'Installed' },
    providers: [
      {
        provider: PROVIDER,
        status: 'Ok',
        plan: PLAN,
        error: null,
        limits: [
          {
            name: 'command code',
            limit_reached: false,
            windows: [{ label: '5h', used_percent: 4.6771898400000005, resets_in: `resets in ${WAIT}` }],
          },
          {
            name: 'credits',
            limit_reached: false,
            windows: [{ label: 'billing', used_percent: 58, resets_in: 'resets in 22d' }],
          },
        ],
      },
      {
        provider: 'gemini',
        status: 'Ok',
        plan: null,
        error: null,
        limits: [
          {
            name: 'Gemini Models',
            limit_reached: true,
            windows: [{ label: 'week', used_percent: 100, resets_in: 'resets in 7d' }],
          },
        ],
      },
    ],
  }
}

function draw(view: UsageView | null = installed()): HTMLElement {
  const { container } = render(UsagePane, { props: { usage: view } })
  return container as HTMLElement
}

describe('a drawn Usage pane', () => {
  it('flips its badge, labels and countdown wording, and never a reading, with no note or bottom button', async () => {
    setLanguage('en')
    const pane = draw()

    const rows = [...pane.querySelectorAll('.uwindow')]
    expect(pane.querySelector('.ubadge')?.textContent?.trim()).toBe('Limit reached')
    expect(rows[1].querySelector('.ulabel')?.textContent).toBe('5 h')
    expect(rows[1].querySelector('.ushare')?.textContent).toBe('5% · resets in 4h')
    expect(rows[2].querySelector('.ulabel')?.textContent).toBe('Credits')
    expect(within(pane).queryByRole('button', { name: 'Check again' })).toBeNull()
    expect(pane.textContent).not.toContain("These numbers come from the shell's own sources")

    setLanguage('es')
    await tick()

    const flipped = [...pane.querySelectorAll('.uwindow')]
    expect(pane.querySelector('.ubadge')?.textContent?.trim()).toBe('Límite alcanzado')
    expect(within(pane).queryByRole('button', { name: 'Comprobar de nuevo' })).toBeNull()
    expect(pane.textContent).not.toContain('Estos números vienen de las propias fuentes de la shell')
    expect(flipped[1].querySelector('.ulabel')?.textContent).toBe('5 h')
    expect(flipped[1].querySelector('.ushare')?.textContent).toBe('5% · reinicia en 4h')
    expect(flipped[2].querySelector('.ulabel')?.textContent).toBe('Créditos')
    // D7: every reading the shell sent keeps its own words and numbers; the
    // card heading draws the approved brand name instead of the raw id.
    expect(pane.textContent).toContain(PROVIDER_NAME)
    expect(pane.textContent).not.toContain(PROVIDER)
    expect(pane.textContent).toContain(PLAN)
    expect(pane.textContent).toContain(SHARE)
    expect(pane.textContent).toContain(WAIT)

    setLanguage('en')
  })

  it('flips the missing-sources state and its one terminal action', async () => {
    setLanguage('en')
    const pane = draw({ status: { type: 'Missing', data: 'not installed' }, providers: [] })

    expect(within(pane).getByText('The usage sources are not installed.')).toBeTruthy()
    expect(within(pane).getByRole('button', { name: 'Install in terminal' })).toBeTruthy()
    expect(within(pane).getByRole('button', { name: 'Check again' })).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(within(pane).getByText('Las fuentes de uso no están instaladas.')).toBeTruthy()
    expect(within(pane).getByRole('button', { name: 'Instalar en la terminal' })).toBeTruthy()
    expect(within(pane).getByRole('button', { name: 'Comprobar de nuevo' })).toBeTruthy()
    expect(pane.textContent).toContain('Son las propias fuentes de la shell')

    setLanguage('en')
  })

  it('flips the reading and the unreadable lines around the shell own reason', async () => {
    setLanguage('en')
    const reading = draw({ status: { type: 'Reading' }, providers: [] })
    expect(within(reading).getByText('Reading the usage...')).toBeTruthy()
    const unreadable = draw({ status: { type: 'Unreadable', data: 'permission denied' }, providers: [] })
    expect(within(unreadable).getByText('Could not read the usage: permission denied')).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(within(reading).getByText('Leyendo el uso...')).toBeTruthy()
    expect(
      within(unreadable).getByText('No se pudo leer el uso: permission denied'),
    ).toBeTruthy()

    setLanguage('en')
  })
})

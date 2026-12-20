// The Usage pane (Límites de uso): the subscription usage the shell's own
// sources report, drawn as one rounded card per provider on a slightly lighter
// dark surface. Each card names the provider on the left and either the plan or
// a red "Limit reached" pill on the right; under it one row per window with the
// window label, a rounded gauge and the right-aligned share + countdown line
// ("4% · resets in 4h"). A provider with no credentials says "no data" and is
// never drawn as a zero, and a provider with no windows says so in its own
// sentence.
//
// The pane reads NOTHING (settings-snapshot): the dialog's one load already
// ran the sources, so appearing costs no run. "Check again" asks the dialog for
// another load through `onRefresh`, and `refreshing` is the quiet line that
// makes the ask visible while it is on its way.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import type { UsageView_Serialize as UsageView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { APP_CSS } from '../styles/sheet'
import UsagePane from './UsagePane.svelte'
import { usageCopy } from './usage-copy'

/** The pane's own words in English, read through the dictionary. */
const copy = usageCopy('en')

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

afterEach(() => {
  cleanup()
  setLanguage('en')
})

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setHandler('open_terminal', () => null)
})

/** The reference's three providers, plus a no-data source that is not drawn. */
function installed(): UsageView {
  return {
    status: { type: 'Installed' },
    providers: [
      {
        provider: 'opencode-go',
        status: 'NoData',
        plan: null,
        error: null,
        limits: [],
      },
      {
        provider: 'commandcode',
        status: 'Ok',
        plan: 'Individual',
        error: null,
        limits: [
          {
            name: 'command code',
            limit_reached: false,
            windows: [
              { label: '5h', used_percent: 4.6771898400000005, resets_in: 'resets in 4h' },
              { label: 'week', used_percent: 38.8, resets_in: 'resets in 6d' },
            ],
          },
          {
            name: 'credits',
            limit_reached: false,
            windows: [{ label: 'billing', used_percent: 58.2, resets_in: 'resets in 22d' }],
          },
        ],
      },
      {
        provider: 'antigravity',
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
      {
        provider: 'claude-bridge',
        status: 'Ok',
        plan: 'Plan Pro',
        error: null,
        limits: [
          {
            name: 'claude',
            limit_reached: false,
            windows: [{ label: 'week', used_percent: 51, resets_in: 'resets in 4d' }],
          },
        ],
      },
    ],
  }
}

/** A load the user asked for, as the dialog would be asked for one. */
function ask(): () => void {
  return vi.fn()
}

function draw(
  view: UsageView | null = installed(),
  refreshing = false,
  onRefresh: () => void = ask(),
): HTMLElement {
  const { container } = render(UsagePane, { props: { usage: view, refreshing, onRefresh } })
  return container as HTMLElement
}

describe('the Usage pane', () => {
  it('draws one rounded card per provider, sorted by peak usage, with the approved brand names', () => {
    const pane = draw()

    // Only the providers with a reading are drawn (the fixture's opencode-go
    // answered no data, as a machine without that credential does), and the one
    // spending most comes first.
    const cards = [...pane.querySelectorAll('section.ucard')]
    expect(cards).toHaveLength(3)
    expect(cards.map((card) => card.querySelector('.uname')?.textContent)).toEqual([
      'Gemini',
      'Command Code',
      'Claude',
    ])
    for (const card of cards) {
      const name = card.querySelector('h4.uname') as HTMLElement
      const labelled = card.getAttribute('aria-labelledby')
      expect(labelled).toBe(name.id)
      expect(document.getElementById(labelled as string)).toBe(name)
    }
  })

  it('keeps the raw provider id as identity and sort key while the heading draws the brand name', () => {
    const quiet = (id: string): UsageView['providers'][number] => ({
      provider: id,
      status: 'Ok',
      plan: null,
      error: null,
      limits: [
        {
          name: 'l',
          limit_reached: false,
          windows: [{ label: 'week', used_percent: 0, resets_in: null }],
        },
      ],
    })
    const pane = draw({
      status: { type: 'Installed' },
      providers: [
        quiet('opencode-go'),
        quiet('commandcode'),
        quiet('claude-bridge'),
        quiet('antigravity'),
      ],
    })

    // Ties sort by the raw provider id, not the brand name; the unknown id
    // travels exactly as the source sent it.
    const cards = [...pane.querySelectorAll('section.ucard')]
    expect(cards.map((card) => card.querySelector('.uname')?.textContent)).toEqual([
      'Gemini',
      'Claude',
      'Command Code',
      'opencode-go',
    ])
    for (const card of cards) {
      const name = card.querySelector('h4.uname') as HTMLElement
      const labelled = card.getAttribute('aria-labelledby')
      expect(labelled).toBe(name.id)
      expect(document.getElementById(labelled as string)).toBe(name)
    }
  })

  it('draws the same brand names in Spanish', () => {
    setLanguage('es')
    const pane = draw()

    expect(
      [...pane.querySelectorAll('.uname')].map((name) => name.textContent),
    ).toEqual(['Gemini', 'Command Code', 'Claude'])
    expect(within(pane).getAllByText('Semanal').length).toBeGreaterThan(0)
  })

  it('puts the plan or the reached badge on the card header right', () => {
    const pane = draw()

    const [gemini, commandcode, claude] = [...pane.querySelectorAll('section.ucard')]
    // Reached: red pill with the word, and no plan pretending otherwise.
    expect(gemini.querySelector('.ubadge')?.textContent).toBe(copy.limitReached)
    expect(gemini.querySelector('.uplan')).toBeNull()
    // Not reached: the muted plan/account name.
    expect(commandcode.querySelector('.uplan')?.textContent).toBe('Individual')
    expect(commandcode.querySelector('.ubadge')).toBeNull()
    expect(claude.querySelector('.uplan')?.textContent).toBe('Plan Pro')
  })

  it('draws one row per window with localized label, gauge and share line', () => {
    const pane = draw()

    const rows = [...pane.querySelectorAll('.uwindow')]
    // One flattened row per window: Gemini's week, Command Code's 5h + week +
    // billing, Claude's week. Limit sub-headings are gone.
    expect(rows.map((row) => row.querySelector('.ulabel')?.textContent)).toEqual([
      'Weekly',
      '5 h',
      'Weekly',
      'Credits',
      'Weekly',
    ])
    expect(pane.querySelector('.ulimit-head')).toBeNull()

    // The right-hand cell reads "X% · countdown", right-aligned, with the
    // percentage split from the muted rest.
    expect(rows[1].querySelector('.ushare')?.textContent).toBe('5% · resets in 4h')
    expect(rows[1].querySelector('.upercent')?.textContent).toBe('5%')
    expect((rows[1].querySelector('.ubar i') as HTMLElement).style.width).toBe('5%')
    expect(rows[1].querySelector('.ubar.danger')).toBeNull()
    expect(rows[1].querySelector('.upercent.reached')).toBeNull()

    expect(rows[2].querySelector('.ushare')?.textContent).toBe('39% · resets in 6d')
    expect(rows[3].querySelector('.ushare')?.textContent).toBe('58% · resets in 22d')
    expect(rows[3].querySelector('.ulabel')?.textContent).toBe('Credits')
    expect(rows[4].querySelector('.ushare')?.textContent).toBe('51% · resets in 4d')

    // Three cells per row, in the order the line reads.
    expect([...rows[0].children].map((cell) => cell.className.split(' ')[0])).toEqual([
      'ulabel',
      'ubar',
      'ushare',
    ])
  })

  it('marks a reached / 100% window in salmon and carries the word in the badge', () => {
    const pane = draw()

    const [gemini] = [...pane.querySelectorAll('section.ucard')]
    const reached = gemini.querySelector('.uwindow') as HTMLElement
    expect(reached.querySelector('.ubar.danger')).toBeTruthy()
    expect(reached.querySelector('.upercent.reached')?.textContent).toBe('100%')
    expect(reached.querySelector('.ushare')?.textContent).toBe('100% · resets in 7d')
    expect(gemini.querySelector('.ubadge')?.textContent).toBe(copy.limitReached)
  })

  it('does not list a provider with no credentials, and never draws it as 0%', () => {
    const pane = draw()

    const names = [...pane.querySelectorAll('.uname')].map((name) => name.textContent)
    expect(names).not.toContain('opencode-go')
    // And no drawn row turns a missing reading into a zero.
    for (const percent of pane.querySelectorAll('.upercent')) {
      expect(percent.textContent).not.toBe('0%')
    }
  })

  it('says a provider has no windows instead of borrowing the no-provider line', () => {
    const pane = draw({
      status: { type: 'Installed' },
      providers: [
        {
          provider: 'claude-bridge',
          status: 'Ok',
          plan: 'Plan Pro',
          error: null,
          limits: [],
        },
      ],
    })

    expect(within(pane).getByText(copy.noWindows)).toBeTruthy()
    expect(within(pane).queryByText(copy.noProviders)).toBeNull()
  })

  it('keeps a failed provider readable with its own reason and no gauge', () => {
    const pane = draw({
      status: { type: 'Installed' },
      providers: [
        {
          provider: 'commandcode',
          status: 'Failed',
          plan: null,
          error: 'timed out',
          limits: [],
        },
      ],
    })

    expect(within(pane).getByText(`${copy.providerFailed}: timed out`)).toBeTruthy()
    expect(pane.querySelector('.uwindow')).toBeNull()
  })

  it('says the sources are not installed, and installs only through the terminal', async () => {
    const pane = draw({ status: { type: 'Missing', data: 'not installed' }, providers: [] })

    expect(within(pane).getByText(copy.missing)).toBeTruthy()
    expect(within(pane).getByRole('button', { name: copy.checkAgain })).toBeTruthy()
    await fireEvent.click(within(pane).getByRole('button', { name: copy.install }))
    expect(handlerArgs('open_terminal')).toEqual([{ action: 'InstallUsageSources' }])
  })

  it('says why an unreadable slice could not be read, and that retrying is safe', () => {
    const pane = draw({ status: { type: 'Unreadable', data: 'permission denied' }, providers: [] })

    expect(within(pane).getByText(copy.cannotRead('permission denied'))).toBeTruthy()
    expect(within(pane).getByRole('button', { name: copy.checkAgain })).toBeTruthy()
  })

  it('says why a failed read failed and offers the retry', () => {
    const pane = draw({ status: { type: 'Failed', data: 'wrong schema' }, providers: [] })

    expect(within(pane).getByText(copy.cannotRead('wrong schema'))).toBeTruthy()
    expect(within(pane).getByRole('button', { name: copy.checkAgain })).toBeTruthy()
  })

  it('draws a quiet line while the read runs, with no spinner and no read of its own', () => {
    const again = ask()
    const pane = draw({ status: { type: 'Reading' }, providers: [] }, false, again)

    expect(within(pane).getByText(copy.reading)).toBeTruthy()
    expect(within(pane).queryByRole('progressbar')).toBeNull()
    expect(within(pane).queryByRole('button', { name: copy.checkAgain })).toBeNull()
    // Nothing was asked for: the dialog's one load is what read this.
    expect(again).not.toHaveBeenCalled()
  })

  it("says the load is running while the user's own re-check is on its way", () => {
    // A reading the last load answered, and a re-check in flight: the same quiet
    // line, so a click that takes seconds is never silent.
    const pane = draw(installed(), true)

    expect(within(pane).getByText(copy.reading)).toBeTruthy()
    expect(pane.querySelector('.ucard')).toBeNull()
  })

  it('says so when the sources answered with no provider at all', () => {
    const pane = draw({ status: { type: 'Installed' }, providers: [] })
    expect(within(pane).getByText(copy.noProviders)).toBeTruthy()
  })

  it('draws no bottom Check again button and no sources note in the data state', () => {
    const again = ask()
    const pane = draw(installed(), false, again)

    expect(within(pane).queryByRole('button', { name: copy.checkAgain })).toBeNull()
    expect(pane.textContent).not.toContain("These numbers come from the shell's own sources")
    expect(pane.querySelector('.acts')).toBeNull()
    // Nothing was asked for: the dialog's one load is what read this.
    expect(again).not.toHaveBeenCalled()
  })

  it('keeps the retry action in the states that still need it, without reading on appear', async () => {
    const again = ask()
    const pane = draw(
      { status: { type: 'Unreadable', data: 'permission denied' }, providers: [] },
      false,
      again,
    )
    expect(again).not.toHaveBeenCalled()

    await fireEvent.click(within(pane).getByRole('button', { name: copy.checkAgain }))

    expect(again).toHaveBeenCalledTimes(1)
    // Still no intent: the pane's one read path is the dialog's load.
    expect(handlerArgs('dispatch_intent')).toEqual([])
  })
})

/** The sheet without its comments: a selector list is never prose. */
const SHEET = APP_CSS.replace(/\/\*[\s\S]*?\*\//g, '')

/** One rule's DECLARATIONS, by its exact selector (spacing normalized). */
function declarations(selector: string): string {
  const exact = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/ /g, '\\s+')
  const pattern = new RegExp(`(?:^|\\n)\\s*${exact}\\s*\\{`)
  const start = pattern.exec(SHEET)
  if (start === null) throw new Error(`no rule for ${selector}`)
  const open = start.index + start[0].length
  return SHEET.slice(open, SHEET.indexOf('}', open))
}

// The stylesheet the markup above depends on: cards on the lighter surface with
// a gap, the reached pill in the danger token, and one three-part row. Every
// assertion reads a DECLARATION out of app.css, never the raw text. What a
// stylesheet read cannot prove - how the cards LOOK in a real window - is
// reported as unverified.
describe("the Usage pane's stylesheet", () => {
  it('separates provider cards by a gap on the lighter dark surface', () => {
    const cards = declarations('.settings-pane .ucards')
    expect(cards).toMatch(/display:\s*flex\s*;/)
    expect(cards).toMatch(/flex-direction:\s*column\s*;/)
    expect(cards).toMatch(/gap:\s*\d+px\s*;/)
    expect(cards).toMatch(/width:\s*100%\s*;/)

    const card = declarations('.settings-pane .ucard')
    expect(card).toMatch(/background:\s*var\(--surface2\)\s*;/)
    expect(card).toMatch(/border:\s*1px solid var\(--border\)\s*;/)
    expect(card).toMatch(/border-radius:\s*\d+px\s*;/)
    expect(card).toMatch(/padding:\s*\d+px\s+\d+px\s*;/)
  })

  it('puts the provider name and the plan/badge on one line at the card edges', () => {
    const head = declarations('.settings-pane .ucard-head')
    expect(head).toMatch(/display:\s*flex\s*;/)
    expect(head).toMatch(/justify-content:\s*space-between\s*;/)
    expect(declarations('.settings-pane .uname')).toMatch(/font-weight:\s*700\s*;/)
    expect(declarations('.settings-pane .uplan')).toMatch(/color:\s*var\(--muted\)\s*;/)
  })

  it('draws the reached badge as a red translucent pill carrying the word', () => {
    const badge = declarations('.settings-pane .ubadge')
    expect(badge).toMatch(/color:\s*var\(--danger\)\s*;/)
    expect(badge).toMatch(/background:\s*color-mix\([^;]*var\(--danger\)/)
    expect(badge).toMatch(/border-radius:\s*999px\s*;/)
  })

  it('draws the three-part row with the accent fill and the danger fill when reached', () => {
    expect(declarations('.settings-pane .uwindow')).toMatch(
      /grid-template-columns:\s*96px\s+minmax\(0,\s*1fr\)\s+auto\s*;/,
    )
    expect(declarations('.settings-pane .ubar')).toMatch(/background:\s*var\(--border\)\s*;/)
    expect(declarations('.settings-pane .ubar i')).toMatch(
      /background:\s*var\(--accent\)\s*;/,
    )
    expect(declarations('.settings-pane .ubar.danger i')).toMatch(
      /background:\s*var\(--danger\)\s*;/,
    )
    expect(declarations('.settings-pane .ushare')).toMatch(/justify-content:\s*flex-end\s*;/)
    expect(declarations('.settings-pane .upercent.reached')).toMatch(
      /color:\s*var\(--danger\)\s*;/,
    )
    expect(declarations('.settings-pane .ureset')).toMatch(/color:\s*var\(--muted\)\s*;/)
  })
})

// The context chip (composer-queued-redesign S1): a minimalist gauge + percent
// chip in the composer row that opens the details popover only when asked. The
// tone is the reader's own scale (`./context`): quiet until 75 %, warning from
// there, danger from 95 %. A null reading is never zero: no reading draws
// nothing, and a just-compacted chat draws a dash.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import type { ContextUsageView_Serialize as ContextUsageView } from '../contract/bindings'
import { invokeCalls, resetTauriMock } from '../test-support/tauri-mock'
import ContextChip from './ContextChip.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
})

function usage(over: Partial<ContextUsageView> = {}): ContextUsageView {
  return { tokens: 70_000, percent: 35, window: 200_000, ...over }
}

function chip(reading: ContextUsageView | null) {
  return render(ContextChip, { props: { usage: reading } })
}

describe('the context chip', () => {
  it('draws a gauge and the percentage, and no popover until asked', () => {
    const { container } = chip(usage())
    const button = container.querySelector('.ctx-chip') as HTMLButtonElement

    expect(button.textContent?.trim()).toBe('35%')
    expect(button.querySelector('svg')).toBeTruthy()
    expect(button.getAttribute('aria-label')).toContain('35')
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('opens a popover with the three readings and the bar when clicked', async () => {
    const { container } = chip(usage())
    await fireEvent.click(container.querySelector('.ctx-chip')!)

    const pop = screen.getByRole('dialog', { name: 'Context' })
    expect(pop.textContent).toContain('Used tokens')
    expect(pop.textContent).toContain('70k')
    expect(pop.textContent).toContain('Context window')
    expect(pop.textContent).toContain('200k')
    expect(pop.textContent).toContain('Usage')
    expect(pop.textContent).toContain('35%')
    expect((pop.querySelector('.bar i') as HTMLElement).style.width).toBe('35%')
    expect(container.querySelector('.ctx-chip')?.getAttribute('aria-expanded')).toBe('true')
  })

  it('closes on Escape and on a click outside, returning focus on Escape', async () => {
    const { container } = chip(usage())
    const button = container.querySelector('.ctx-chip') as HTMLButtonElement
    await fireEvent.click(button)
    await fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' })
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(document.activeElement).toBe(button)

    await fireEvent.click(button)
    expect(screen.getByRole('dialog')).toBeTruthy()
    await fireEvent.pointerDown(document.body)
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('turns to the warning tone past 75 % and danger past 95 %', () => {
    for (const [percent, tone] of [
      [35, null],
      [80, 'warning'],
      [97, 'danger'],
    ] as const) {
      const { container } = chip(usage({ percent: percent as number }))
      const button = container.querySelector('.ctx-chip')!
      expect(button.classList.contains('warning')).toBe(tone === 'warning')
      expect(button.classList.contains('danger')).toBe(tone === 'danger')
      cleanup()
    }
  })

  it('draws a dash and an empty bar for a chat that just compacted', async () => {
    const { container } = chip(usage({ tokens: null, percent: null }))
    const button = container.querySelector('.ctx-chip') as HTMLButtonElement
    expect(button.textContent).toContain('\u2013')

    await fireEvent.click(button)
    const pop = screen.getByRole('dialog')
    expect(pop.textContent).toContain('\u2013')
    expect(pop.querySelector('.bar i')).toBeNull()
  })

  it('draws nothing at all while there is no reading', () => {
    expect(chip(null).container.querySelector('.ctx-chip')).toBeNull()
    cleanup()
    expect(chip(usage({ tokens: null, percent: null, window: null })).container.querySelector('.ctx-chip')).toBeNull()
  })

  it('asks the shell nothing: the push is the only source of a reading', async () => {
    chip(usage())
    await Promise.resolve()

    expect(invokeCalls).toEqual([])
  })
})

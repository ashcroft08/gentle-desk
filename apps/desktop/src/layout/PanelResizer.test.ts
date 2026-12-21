// The resize handles (panel-resize): an accessible vertical separator that
// previews a drag live, commits one SetPanelWidths on release, steps with the
// arrow keys, jumps with Home/End and resets on double-click.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { tick } from 'svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { adoptPanelWidths, panelWidths } from './widths.svelte'
import { DEFAULT_PANEL_WIDTHS, PANEL_STEP, type PanelKey } from './panels'
import PanelResizer from './PanelResizer.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const LABELS: Record<PanelKey, string> = {
  sidebar: 'Resize sidebar',
  status: 'Resize status panel',
  thread: 'Resize agent thread',
  terminal: 'Resize terminal',
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  adoptPanelWidths(DEFAULT_PANEL_WIDTHS)
})

afterEach(cleanup)

function handle(kind: PanelKey = 'sidebar'): HTMLElement {
  render(PanelResizer, { props: { kind, label: LABELS[kind] } })
  return screen.getByRole('separator', { name: LABELS[kind] })
}

function setWidthsIntents(): Record<string, number>[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, number> })
    .filter((intent) => intent.type === 'SetPanelWidths')
    .map((intent) => intent.data as Record<string, number>)
}

function pointer(type: string, init: { clientX: number; pointerId?: number; button?: number }): Event {
  const event = new Event(type, { bubbles: true, cancelable: true })
  Object.defineProperty(event, 'clientX', { value: init.clientX })
  Object.defineProperty(event, 'pointerId', { value: init.pointerId ?? 1 })
  Object.defineProperty(event, 'button', { value: init.button ?? 0 })
  return event
}

describe('the resize handle', () => {
  it('is a vertical separator naming its panel and its range', () => {
    const bar = handle('sidebar')

    expect(bar.getAttribute('aria-orientation')).toBe('vertical')
    expect(bar.getAttribute('aria-valuenow')).toBe('280')
    expect(bar.getAttribute('aria-valuemin')).toBe('220')
    expect(bar.getAttribute('aria-valuemax')).toBe('420')
    expect(bar.getAttribute('tabindex')).toBe('0')
  })

  it('steps with the arrow keys in the panel side s direction and commits', async () => {
    const bar = handle('sidebar')

    await fireEvent.keyDown(bar, { key: 'ArrowRight' })
    await tick()
    expect(panelWidths.sidebar).toBe(280 + PANEL_STEP)
    expect(bar.getAttribute('aria-valuenow')).toBe(String(280 + PANEL_STEP))
    await waitFor(() =>
      expect(setWidthsIntents()).toEqual([
        { sidebar: 280 + PANEL_STEP, status: 320, thread: 360, terminal: 480 },
      ]),
    )

    await fireEvent.keyDown(bar, { key: 'ArrowLeft' })
    await tick()
    expect(panelWidths.sidebar).toBe(280)
    await waitFor(() => expect(setWidthsIntents()).toHaveLength(2))
  })

  it('moves the right-hand panels the opposite way: ArrowLeft widens them', async () => {
    const bar = handle('status')

    await fireEvent.keyDown(bar, { key: 'ArrowLeft' })
    await tick()
    expect(panelWidths.status).toBe(320 + PANEL_STEP)
    await fireEvent.keyDown(bar, { key: 'ArrowRight' })
    await tick()
    expect(panelWidths.status).toBe(320)
    await waitFor(() => expect(setWidthsIntents()).toHaveLength(2))
    expect(setWidthsIntents()[0]).toEqual({ sidebar: 280, status: 320 + PANEL_STEP, thread: 360, terminal: 480 })
  })

  it('jumps to the range ends with Home and End, and the terminal reaches 900', async () => {
    const bar = handle('thread')

    await fireEvent.keyDown(bar, { key: 'Home' })
    await tick()
    expect(panelWidths.thread).toBe(260)
    await fireEvent.keyDown(bar, { key: 'End' })
    await tick()
    expect(panelWidths.thread).toBe(900)
    await waitFor(() => expect(setWidthsIntents()).toHaveLength(2))
    expect(panelWidths.terminal).toBe(480)
  })

  it('previews a drag live without sending, then commits once on release', async () => {
    const bar = handle('status')
    adoptPanelWidths(DEFAULT_PANEL_WIDTHS)

    await fireEvent(bar, pointer('pointerdown', { clientX: 500 }))
    await fireEvent(bar, pointer('pointermove', { clientX: 460 }))
    await tick()

    expect(panelWidths.status).toBe(360)
    expect(bar.getAttribute('aria-valuenow')).toBe('360')
    expect(setWidthsIntents()).toEqual([])

    await fireEvent(bar, pointer('pointerup', { clientX: 460 }))
    await waitFor(() =>
      expect(setWidthsIntents()).toEqual([{ sidebar: 280, status: 360, thread: 360, terminal: 480 }]),
    )
  })

  it('clamps a drag into the range and sends nothing when the width did not change', async () => {
    const bar = handle('sidebar')
    adoptPanelWidths({ sidebar: 420, status: 320, thread: 360, terminal: 480 })

    await fireEvent(bar, pointer('pointerdown', { clientX: 420 }))
    await fireEvent(bar, pointer('pointermove', { clientX: 520 }))
    await fireEvent(bar, pointer('pointerup', { clientX: 520 }))
    await tick()

    expect(panelWidths.sidebar).toBe(420)
    expect(setWidthsIntents()).toEqual([])
  })

  it('resets the panel to its default on double-click', async () => {
    adoptPanelWidths({ sidebar: 400, status: 420, thread: 500, terminal: 480 })
    const bar = handle('sidebar')

    await fireEvent.dblClick(bar)
    await tick()

    expect(panelWidths.sidebar).toBe(280)
    await waitFor(() =>
      expect(setWidthsIntents()).toEqual([{ sidebar: 280, status: 420, thread: 500, terminal: 480 }]),
    )
  })
})

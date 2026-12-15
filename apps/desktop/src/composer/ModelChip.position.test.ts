// The composer's model picker keeps the whole popover inside the chat column
// (S1): the placement helper computes the offset and width cap, and this file
// pins that PillSelect actually applies them when the list opens.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ModelChipView } from '../contract/bindings'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import Composer from './Composer.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const READY: ModelChipView = {
  status: { type: 'Ready' },
  models: [
    { provider: 'prov', model_id: 'm1', name: 'Model One', reasoning: true },
    { provider: 'prov', model_id: 'm2', name: 'Model Two', reasoning: false },
  ],
  current: { provider: 'prov', model_id: 'm1', name: 'Model One', reasoning: true },
  thinking_level: 'high',
  thinking_levels: ['off', 'high'],
}

const originalRect = HTMLElement.prototype.getBoundingClientRect

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => Promise.resolve(null))
  // jsdom lays nothing out: give the pill and its popover a real geometry.
  HTMLElement.prototype.getBoundingClientRect = function rect(this: HTMLElement): DOMRect {
    if (this.classList.contains('pill-select')) return new DOMRect(20, 500, 100, 28)
    if (this.classList.contains('popover')) return new DOMRect(0, 200, 320, 260)
    return new DOMRect(0, 0, 0, 0)
  }
})

afterEach(() => {
  HTMLElement.prototype.getBoundingClientRect = originalRect
  cleanup()
})

describe('the model picker stays inside the window', () => {
  it('applies the clamped left offset and width cap when it opens (S1)', async () => {
    render(Composer, { props: { chat: 'c1', chip: READY } })
    await fireEvent.click(screen.getByRole('button', { name: 'Model' }))
    await tick()

    const popover = screen.getByRole('listbox', { name: 'Model' }) as HTMLElement
    // Pill at x=20..120, 320 px wide: the old right alignment put its left at
    // -200; the window's 8 px gap puts it at 8, i.e. -12 from the pill.
    expect(popover.style.left).toBe('-12px')
    expect(popover.style.maxWidth).toBe('320px')
  })
})

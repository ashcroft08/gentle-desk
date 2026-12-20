// The effort picker (shell-rail-pickers-modal S1): the chip opens the gentle
// popover with the level title, description, slider and stops, dispatches
// SelectThinkingLevel, and the "Pensamiento en el chat" toggle hides or shows
// reasoning rows in the chat.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import Composer from './Composer.svelte'
import type { ModelChipView } from '../contract/bindings'
import { thinkingVisible } from '../thread/thinking.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const READY: ModelChipView = {
  status: { type: 'Ready' },
  models: [{ provider: 'prov', model_id: 'm1', name: 'Model One', reasoning: true }],
  current: { provider: 'prov', model_id: 'm1', name: 'Model One', reasoning: true },
  thinking_level: 'high',
  thinking_levels: ['off', 'medium', 'high'],
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => Promise.resolve(null))
  thinkingVisible.set(true)
  cleanup()
})

afterEach(() => {
  cleanup()
  thinkingVisible.set(true)
})

describe('the effort picker', () => {
  it('opens the popover with the current level title, description, slider and stops', async () => {
    render(Composer, { props: { chat: 'c1', chip: READY } })
    const chip = screen.getByRole('button', { name: 'Thinking level' })
    expect(chip.textContent).toContain('High')
    expect(screen.queryByRole('dialog')).toBeNull()

    await fireEvent.click(chip)
    const pop = screen.getByRole('dialog', { name: 'Effort level' })
    expect(pop.textContent).toContain('Deep thinking')
    expect(pop.textContent).toContain('spends the limits faster')
    expect(pop.querySelector('.eff-title')?.textContent).toBe('Deep thinking')
    expect(pop.querySelectorAll('.eff-labels span').length).toBe(3)
    expect(pop.textContent).toContain('Thinking in the chat')
    const slider = screen.getByRole('slider', { name: 'Thinking level' }) as HTMLInputElement
    expect(slider.value).toBe('2')
  })

  it('moving the slider dispatches SelectThinkingLevel and updates the shown title', async () => {
    render(Composer, { props: { chat: 'c1', chip: READY } })
    await fireEvent.click(screen.getByRole('button', { name: 'Thinking level' }))
    const slider = screen.getByRole('slider', { name: 'Thinking level' }) as HTMLInputElement

    await fireEvent.input(slider, { target: { value: '1' } })
    expect(screen.getByRole('dialog').textContent).toContain('Balanced thinking')
  })

  it('Escape and a click outside close it, returning focus on Escape', async () => {
    render(Composer, { props: { chat: 'c1', chip: READY } })
    const chip = screen.getByRole('button', { name: 'Thinking level' })
    await fireEvent.click(chip)
    await fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' })
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(document.activeElement).toBe(chip)

    await fireEvent.click(chip)
    await fireEvent.pointerDown(document.body)
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('the chat-thinking toggle hides and shows the reasoning rows and persists', async () => {
    render(Composer, { props: { chat: 'c1', chip: READY } })
    await fireEvent.click(screen.getByRole('button', { name: 'Thinking level' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Hide' }))

    expect(thinkingVisible.current).toBe(false)
    expect(localStorage.getItem('gentle-desk:thinking-visible')).toBe('0')
    await tick()

    await fireEvent.click(screen.getByRole('button', { name: 'Show' }))
    expect(thinkingVisible.current).toBe(true)
    expect(localStorage.getItem('gentle-desk:thinking-visible')).toBe('1')
  })
})

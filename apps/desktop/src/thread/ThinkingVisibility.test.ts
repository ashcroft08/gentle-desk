// The "Pensamiento en el chat" toggle (shell-rail-pickers-modal S1): Ocultar
// removes the reasoning rows from the transcript, Mostrar brings them back, and
// the choice persists across mounts.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ChatItemView_Serialize as Item } from '../contract/bindings'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import Thread from './Thread.svelte'
import { thinkingVisible } from './thinking.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const ITEMS: Item[] = [
  {
    kind: 'Message',
    data: { id: 'm1', role: 'User', text: 'hola', streaming: false, error: null, images: [] },
  },
  {
    kind: 'Thinking',
    data: { id: 't1', text: 'I should answer briefly.', streaming: false, duration_ms: 900 },
  },
]

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  thinkingVisible.set(true)
})

afterEach(() => {
  cleanup()
  thinkingVisible.set(true)
})

describe('thinking visibility in the chat', () => {
  it('draws reasoning rows by default and hides them when Ocultar is chosen', async () => {
    const drawn = render(Thread, { props: { items: ITEMS, foregroundChat: 'c1' } })
    expect(drawn.container.querySelector('.think-row')).toBeTruthy()

    thinkingVisible.set(false)
    await tick()
    expect(drawn.container.querySelector('.think-row')).toBeNull()

    thinkingVisible.set(true)
    await tick()
    expect(drawn.container.querySelector('.think-row')).toBeTruthy()
  })

  it('keeps the preference in localStorage across mounts', () => {
    thinkingVisible.set(false)
    expect(localStorage.getItem('gentle-desk:thinking-visible')).toBe('0')
    cleanup()
    render(Thread, { props: { items: ITEMS, foregroundChat: 'c1' } })
    expect(document.querySelector('.think-row')).toBeNull()
  })
})

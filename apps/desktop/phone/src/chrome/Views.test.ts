// The Chat | Agentes selector of a chat (phone-access S5, artboard screens B and
// C): one tablist, the selected view marked for a screen reader, the agent count
// beside the word, and the keyboard walking the two tabs - which is what `role=tab`
// promises.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { phoneCopy } from '../copy'
import Views from './Views.svelte'

const ES = phoneCopy('es')

afterEach(cleanup)

describe('the view of a chat', () => {
  it('draws both tabs with the count of agents, and marks the one that is drawn', () => {
    render(Views, { view: 'chat', agents: 2, copy: ES, onSelect: () => {} })

    const tabs = screen.getAllByRole('tab')
    expect(tabs.map((tab) => tab.textContent?.trim())).toEqual(['Chat', 'Agentes 2'])
    expect(tabs[0].getAttribute('aria-selected')).toBe('true')
    expect(tabs[1].getAttribute('aria-selected')).toBe('false')
    expect(screen.getByRole('tablist', { name: 'Vista del chat' })).toBeTruthy()
  })

  it('draws no count on a chat with no agents', () => {
    render(Views, { view: 'chat', agents: 0, copy: ES, onSelect: () => {} })

    expect(screen.getAllByRole('tab').map((tab) => tab.textContent?.trim())).toEqual([
      'Chat',
      'Agentes',
    ])
  })

  it('switches the view on a tap', async () => {
    const onSelect = vi.fn()
    render(Views, { view: 'chat', agents: 0, copy: ES, onSelect })

    await fireEvent.click(screen.getByRole('tab', { name: 'Agentes' }))

    expect(onSelect).toHaveBeenCalledWith('agents')
  })

  it('walks the tabs with the arrow keys, Home and End', async () => {
    const onSelect = vi.fn()
    render(Views, { view: 'chat', agents: 0, copy: ES, onSelect })
    const [chat, agents] = screen.getAllByRole('tab')

    await fireEvent.keyDown(chat, { key: 'ArrowRight' })
    expect(onSelect).toHaveBeenLastCalledWith('agents')

    await fireEvent.keyDown(agents, { key: 'ArrowLeft' })
    expect(onSelect).toHaveBeenLastCalledWith('chat')

    await fireEvent.keyDown(chat, { key: 'End' })
    expect(onSelect).toHaveBeenLastCalledWith('agents')

    await fireEvent.keyDown(agents, { key: 'Home' })
    expect(onSelect).toHaveBeenLastCalledWith('chat')

    // A key the tablist does not use leaves the view alone.
    onSelect.mockClear()
    await fireEvent.keyDown(chat, { key: 'a' })
    expect(onSelect).not.toHaveBeenCalled()
  })
})

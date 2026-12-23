// The right-edge navigation rail (shell-rail-pickers-modal T5): arrow toggle,
// right-panel view switches, Agents, Usage, Profile, Engram and Settings moves.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import PanelRail from './PanelRail.svelte'

afterEach(cleanup)

function draw(over: Record<string, unknown> = {}) {
  const handlers = {
    onTogglePanel: vi.fn(),
    onSelectView: vi.fn(),
    onOpenAgents: vi.fn(),
    onToggleUsage: vi.fn(),
    onToggleProfile: vi.fn(),
    onOpenEngram: vi.fn(),
    onOpenSettings: vi.fn(),
  }
  const drawn = render(PanelRail, {
    props: { chatOpen: true, panelOpen: true, view: 'files', ...handlers, ...over },
  })
  return { ...drawn, handlers }
}

describe('the right rail', () => {
  it('draws the arrow and the chat views with the selected one pressed', () => {
    draw({ view: 'tasks' })

    expect(screen.getByRole('navigation', { name: 'Navigation' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Hide panel' }).getAttribute('aria-pressed')).toBe(
      'true',
    )
    expect(screen.getByRole('button', { name: 'Tasks' }).getAttribute('aria-pressed')).toBe('true')
    expect(screen.getByRole('button', { name: 'Files and changes' }).getAttribute('aria-pressed')).toBe(
      'false',
    )
    expect(screen.getByRole('button', { name: 'Agents' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Usage' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Profile' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Engram' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Settings' })).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'Review' })).toBeNull()
  })

  it('reports every action with its own callback', async () => {
    const { handlers } = draw({ panelOpen: false, view: 'files' })

    expect(screen.getByRole('button', { name: 'Show panel' })).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: 'Show panel' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Files and changes' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Tasks' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Agents' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Usage' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Profile' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Engram' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Settings' }))

    expect(handlers.onTogglePanel).toHaveBeenCalledTimes(1)
    expect(handlers.onSelectView.mock.calls).toEqual([['files'], ['tasks']])
    expect(handlers.onOpenAgents).toHaveBeenCalledTimes(1)
    expect(handlers.onToggleUsage).toHaveBeenCalledTimes(1)
    expect(handlers.onToggleProfile).toHaveBeenCalledTimes(1)
    expect(handlers.onOpenEngram).toHaveBeenCalledTimes(1)
    expect(handlers.onOpenSettings).toHaveBeenCalledTimes(1)
  })

  it('points the panel arrow toward the rail while open and outward while closed', () => {
    const { rerender } = draw({ panelOpen: true })
    const openButton = document.querySelector('[data-rail="panel"]') as HTMLElement
    expect(openButton.querySelector('.rail-arrow.closed')).toBeNull()
    expect(openButton.querySelector('path[d="m8 15 3-3-3-3"]')).not.toBeNull()

    rerender({ chatOpen: true, panelOpen: false, view: 'files' })
    const closedButton = document.querySelector('[data-rail="panel"]') as HTMLElement
    expect(closedButton.querySelector('.rail-arrow.closed')).not.toBeNull()
    expect(closedButton.querySelector('path[d="m8 15 3-3-3-3"]')).not.toBeNull()
  })

  it('draws the Terminal view and reports it selected', async () => {
    const { handlers } = draw({ panelOpen: true, view: 'files' })

    const terminal = screen.getByRole('button', { name: 'Terminal' })
    expect(terminal.querySelector('path[d="m4 17 6-6-6-6"]')).not.toBeNull()
    expect(screen.queryByRole('button', { name: 'Review' })).toBeNull()
    expect(terminal.getAttribute('aria-pressed')).toBe('false')
    await fireEvent.click(terminal)
    expect(handlers.onSelectView.mock.calls).toEqual([['terminal']])
  })

  it('with no chat open keeps Engram and Settings and hides chat-only controls', () => {
    draw({ chatOpen: false })

    for (const name of ['Files and changes', 'Tasks', 'Terminal', 'Agents', 'Usage', 'Profile']) {
      expect(screen.queryByRole('button', { name })).toBeNull()
    }
    expect(screen.queryByRole('button', { name: 'Review' })).toBeNull()
    expect(screen.getByRole('button', { name: 'Engram' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Settings' })).toBeTruthy()
  })
})

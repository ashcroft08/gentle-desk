// The sidebar toggle now wears the arrow panel icon (shell-rail-pickers-modal T5):
// it names what it does, reports whether the sidebar is expanded, and turns the
// arrow around when the sidebar is folded.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import SidebarToggle from './SidebarToggle.svelte'

afterEach(cleanup)

describe('the sidebar toggle', () => {
  it('draws the arrow panel icon and reports an expanded sidebar', () => {
    const { container } = render(SidebarToggle, { props: { collapsed: false } })

    expect(container.querySelector('svg path')).toBeTruthy()
    expect(container.querySelector('.side-toggle-arrow')?.classList.contains('closed')).toBe(false)
    expect(screen.getByRole('button').getAttribute('aria-expanded')).toBe('true')
  })

  it('turns the arrow around while the sidebar is folded', () => {
    const { container } = render(SidebarToggle, { props: { collapsed: true } })

    expect(container.querySelector('.side-toggle-arrow')?.classList.contains('closed')).toBe(true)
    expect(screen.getByRole('button').getAttribute('aria-expanded')).toBe('false')
  })

  it('swaps the arrow when the state flips, and still passes the click through', async () => {
    const onToggle = vi.fn()
    const { container, rerender } = render(SidebarToggle, {
      props: { collapsed: false, onToggle },
    })
    expect(container.querySelector('.side-toggle-arrow')?.classList.contains('closed')).toBe(false)

    await rerender({ collapsed: true, onToggle })
    expect(container.querySelector('.side-toggle-arrow')?.classList.contains('closed')).toBe(true)

    await fireEvent.click(screen.getByRole('button'))
    expect(onToggle).toHaveBeenCalledTimes(1)
  })
})

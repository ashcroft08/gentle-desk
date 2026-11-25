// The sidebar toggle (responsive-sidebar S1, and the maintainer's 0.9.0 note): the
// button's icon shows the sidebar's STATE - the side column painted while the
// sidebar is open, outlined while it is folded - and its accessible name and
// `aria-expanded` keep reporting the same state they always did.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import SidebarToggle from './SidebarToggle.svelte'

afterEach(cleanup)

/** The painted elements inside the button's icon: the filled `rect`s. */
function painted(): number {
  return document.querySelectorAll('svg rect[fill="currentColor"]').length
}

describe('the sidebar toggle', () => {
  it('paints the side column while the sidebar is open', () => {
    render(SidebarToggle, { props: { collapsed: false } })

    expect(painted()).toBe(1)
    expect(screen.getByRole('button').getAttribute('aria-expanded')).toBe('true')
  })

  it('draws only the outline while the sidebar is folded', () => {
    render(SidebarToggle, { props: { collapsed: true } })

    expect(painted()).toBe(0)
    // The outline and its divider are still there: it is the same window.
    expect(document.querySelectorAll('svg path').length).toBe(2)
    expect(screen.getByRole('button').getAttribute('aria-expanded')).toBe('false')
  })

  it('swaps the icon when the state flips, and still passes the click through', async () => {
    const onToggle = vi.fn()
    const { rerender } = render(SidebarToggle, { props: { collapsed: false, onToggle } })
    expect(painted()).toBe(1)

    await rerender({ collapsed: true, onToggle })
    expect(painted()).toBe(0)

    await fireEvent.click(screen.getByRole('button'))
    expect(onToggle).toHaveBeenCalledTimes(1)
  })
})

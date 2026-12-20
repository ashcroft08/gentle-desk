// The Settings dot (0.1.14 / packages-status T3): the right rail's Settings
// button promises an update with a 6px accent dot and says it in words too.
import { afterEach, describe, expect, it } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import type {
  PackagesView_Serialize as PackagesView,
  UpdatesView_Serialize as UpdatesView,
} from '../contract/bindings'
import { updateWaiting } from '../update/dot'
import PanelRail from '../panel/PanelRail.svelte'

afterEach(cleanup)

const SETTINGS = 'Settings'
const WAITING = 'Settings - an update is available'

function packages(over: Partial<PackagesView> = {}): PackagesView {
  return {
    available: false,
    behind: [],
    unknown: false,
    truncated: false,
    unchecked: false,
    checked: null,
    ...over,
  }
}

function updates(
  behind: boolean,
  packagesView: PackagesView = packages(),
  which: 'pi' | 'shell' = 'shell',
): UpdatesView {
  const piBehind = { current: '1.5.2', latest: '2.0.5', update_available: true }
  const piLevel = { current: '2.0.5', latest: '2.0.5', update_available: false }
  const shellBehind = { current: '4.7.0', latest: '4.8.0', update_available: true }
  const shellLevel = { current: '4.8.0', latest: '4.8.0', update_available: false }
  return {
    status: 'Ready',
    desk: { current: '0.1.14', latest: '0.1.14', update_available: false },
    pi: behind && which === 'pi' ? piBehind : piLevel,
    shell: behind && which === 'shell' ? shellBehind : shellLevel,
    packages: packagesView,
  }
}

function draw(view: UpdatesView) {
  return render(PanelRail, { props: { chatOpen: false, settingsWaiting: updateWaiting(view) } })
}

describe('the Settings rail button that promises an update', () => {
  it('draws one dot on the Settings button when a terminal row is behind', () => {
    const { container } = draw(updates(true))
    const gear = screen.getByRole('button', { name: WAITING })
    const dot = container.querySelector('[data-rail="settings"] .dot')
    expect(dot).not.toBeNull()
    expect(gear.contains(dot)).toBe(true)
    expect(dot?.textContent).toBe('')
  })

  it('says it in words too, so colour is never the only channel', () => {
    draw(updates(true))
    expect(screen.getByRole('button', { name: WAITING })).toBeTruthy()
  })

  it('draws the dot when pi is behind', () => {
    const { container } = draw(updates(true, packages(), 'pi'))
    expect(container.querySelector('[data-rail="settings"] .dot')).not.toBeNull()
  })

  it('draws no dot when nothing this app updates from a terminal is behind', () => {
    const { container } = draw(updates(false))
    const gear = screen.getByRole('button', { name: SETTINGS })
    expect(gear.querySelector('.dot')).toBeNull()
    expect(container.querySelector('[data-rail="settings"] .dot')).toBeNull()
  })

  it('draws the dot for a package pi reports as behind', () => {
    const behind = packages({ available: true, behind: [{ name: 'pkg' }] })
    const { container } = draw(updates(false, behind))
    expect(container.querySelector('[data-rail="settings"] .dot')).not.toBeNull()
    expect(screen.getByRole('button', { name: WAITING })).toBeTruthy()
  })

  it('stays dark for a package read that never ran or could not run', () => {
    for (const packagesView of [
      packages({ available: false, unknown: true }),
      packages({ available: true, unknown: true }),
    ]) {
      const { container } = draw(updates(false, packagesView))
      expect(screen.getByRole('button', { name: SETTINGS })).toBeTruthy()
      expect(container.querySelector('[data-rail="settings"] .dot')).toBeNull()
      cleanup()
    }
  })
})

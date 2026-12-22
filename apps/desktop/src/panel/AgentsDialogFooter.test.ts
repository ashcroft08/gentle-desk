import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { setLanguage } from '../i18n/language.svelte'
import type { HelperRowView_Serialize as HelperRow } from '../contract/bindings'
import AgentsDialogFooter from './AgentsDialogFooter.svelte'

function task(status: HelperRow['status']): HelperRow {
  return { id: 'h1', title: 't', agent: 'a', status, status_label: status.toLowerCase(), turns: 0, tool_calls: 0, last_step: null, error: null } as HelperRow
}

beforeEach(() => setLanguage('en'))
afterEach(cleanup)

describe('the Agents footer', () => {
  it('shows Stop only for a running selected agent outside Trabajos (jobs-controls S3)', async () => {
    const onStop = vi.fn()
    const { rerender } = render(AgentsDialogFooter, {
      props: { selected: task('Done'), filter: 'all', tab: 'agents', onStop },
    })
    await tick()
    expect(screen.queryByRole('button', { name: 'Stop' })).toBeNull()

    await rerender({ selected: task('Running'), filter: 'all', tab: 'agents', onStop })
    const stop = screen.getByRole('button', { name: 'Stop' }) as HTMLButtonElement
    expect(stop.disabled).toBe(false)
    await fireEvent.click(stop)
    expect(onStop).toHaveBeenCalledOnce()

    await rerender({ selected: task('Running'), filter: 'all', tab: 'activity', onStop })
    expect(screen.getByRole('button', { name: 'Stop' })).toBeTruthy()

    // Detener is agent-only: never shown on the Trabajos tab, even with a
    // running agent selected.
    await rerender({ selected: task('Running'), filter: 'all', tab: 'jobs', onStop })
    expect(screen.queryByRole('button', { name: 'Stop' })).toBeNull()
  })

  it('opens the filter menu, picks a filter and closes with Escape', async () => {
    const onFilter = vi.fn()
    render(AgentsDialogFooter, {
      props: { selected: null, filter: 'all', tab: 'agents', onFilter },
    })
    await tick()
    await fireEvent.click(screen.getByRole('button', { name: /Filter: All/ }))
    const menu = screen.getByRole('menu', { name: 'Filter agents' })
    expect(within(menu).getAllByRole('menuitemradio').map((item) => item.textContent?.trim())).toEqual([
      'All',
      'Running',
      'Waiting',
      'Queued',
      'Finished',
    ])
    await fireEvent.click(within(menu).getByRole('menuitemradio', { name: 'Finished' }))
    expect(onFilter).toHaveBeenCalledWith('finished')
    expect(screen.queryByRole('menu')).toBeNull()

    await fireEvent.click(screen.getByRole('button', { name: /Filter: All/ }))
    const item = screen.getByRole('menuitemradio', { name: 'Waiting' })
    item.focus()
    await fireEvent.keyDown(item, { key: 'Escape' })
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('shows Back to agents only outside the Agents tab and closes from the footer', async () => {
    const onBack = vi.fn()
    const onClose = vi.fn()
    const { rerender } = render(AgentsDialogFooter, {
      props: { selected: null, filter: 'all', tab: 'agents', onBack, onClose },
    })
    await tick()
    expect(screen.queryByRole('button', { name: /Back to agents/ })).toBeNull()
    await fireEvent.click(screen.getByRole('button', { name: 'Close agents' }))
    expect(onClose).toHaveBeenCalledOnce()

    await rerender({ selected: null, filter: 'all', tab: 'activity', onBack, onClose })
    const back = screen.getByRole('button', { name: /Back to agents/ })
    await fireEvent.click(back)
    expect(onBack).toHaveBeenCalledOnce()
  })

  it('speaks Spanish when the app language is Spanish', async () => {
    setLanguage('es')
    const { rerender } = render(AgentsDialogFooter, {
      props: { selected: task('Running'), filter: 'finished', tab: 'jobs' },
    })
    await tick()
    expect(screen.queryByRole('button', { name: 'Detener' })).toBeNull()
    expect(screen.getByRole('button', { name: /Filtro: Terminados/ })).toBeTruthy()
    expect(screen.getByRole('button', { name: /Volver a los agentes/ })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Cerrar agentes' })).toBeTruthy()

    await rerender({ selected: task('Running'), filter: 'finished', tab: 'activity' })
    expect(screen.getByRole('button', { name: 'Detener' })).toBeTruthy()
  })
})

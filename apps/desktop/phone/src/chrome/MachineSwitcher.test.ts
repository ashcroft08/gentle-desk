// The header machine selector (phone-hub T5c, S1-S3): this machine plus the
// paired machines, the persisted choice, and the fixed 503/504 message.
import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { phoneCopy } from '../copy'
import { MACHINE_STORAGE_KEY, type Machine } from '../machines'
import {
  chooseMachine,
  loadMachines,
  machineNotice,
  resetMachineState,
  selectedMachine,
} from '../machines.svelte'
import { apiFetch, apiUrl } from '../request'
import MachineSwitcher from './MachineSwitcher.svelte'

const EN = phoneCopy('en')
const ES = phoneCopy('es')
const ID = '0123456789abcdef0123456789abcdef'
const MACHINES: Machine[] = [
  { id: ID, name: 'Laptop', online: true, last_seen: 1700000000 },
  { id: 'fedcba9876543210fedcba9876543210', name: 'Desktop', online: false, last_seen: null },
]

function answer(status: number, body: unknown): void {
  vi.stubGlobal('fetch', async () => ({
    ok: status >= 200 && status < 300,
    status,
    json: async () => body,
  }) as Response)
}

beforeEach(() => {
  resetMachineState()
  localStorage.clear()
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  localStorage.clear()
  resetMachineState()
})

describe('the machine switcher', () => {
  it('stays out of the single-machine header when the hub answers 404', async () => {
    answer(404, {})

    await loadMachines()
    render(MachineSwitcher, { copy: EN })

    expect(screen.queryByRole('combobox')).toBeNull()
  })

  it('lists this machine and the paired machines, and persists the choice', async () => {
    answer(200, MACHINES)
    await loadMachines()
    const { container } = render(MachineSwitcher, { copy: EN })

    const select = within(container).getByRole('combobox', { name: EN.machineLabel }) as HTMLSelectElement
    expect(select.value).toBe('')
    expect([...select.options].map((option) => option.textContent)).toEqual([
      EN.thisMachine,
      'Laptop',
      'Desktop',
    ])

    await fireEvent.change(select, { target: { value: ID } })
    await tick()

    expect(selectedMachine()).toBe(ID)
    expect(localStorage.getItem(MACHINE_STORAGE_KEY)).toBe(ID)
    expect(apiUrl('api/send')).toBe(`api/m/${ID}/api/send`)

    await fireEvent.change(select, { target: { value: '' } })
    await tick()

    expect(selectedMachine()).toBeNull()
    expect(localStorage.getItem(MACHINE_STORAGE_KEY)).toBeNull()
    expect(apiUrl('api/send')).toBe('api/send')
  })

  it('shows the fixed 503/504 message on a selected machine and still lets the user go back', async () => {
    answer(200, MACHINES)
    await loadMachines()
    chooseMachine(ID)
    const { container } = render(MachineSwitcher, { copy: EN })
    const select = within(container).getByRole('combobox', { name: EN.machineLabel }) as HTMLSelectElement

    answer(503, 'the machine is offline or not paired')
    await apiFetch('api/saved')
    await tick()
    expect(machineNotice()).toBe('unavailable')
    expect(within(container).getByRole('status').textContent).toContain(EN.machineOffline)
    expect(select.disabled).toBe(false)

    answer(504, 'the machine did not answer in time')
    await apiFetch('api/saved')
    await tick()
    expect(within(container).getByRole('status').textContent).toContain(EN.machineTimeout)

    await fireEvent.change(select, { target: { value: '' } })
    await tick()
    expect(within(container).queryByRole('status')).toBeNull()
    expect(selectedMachine()).toBeNull()
  })

  it('speaks Spanish for the selector and the fixed messages', async () => {
    answer(200, MACHINES)
    await loadMachines()
    chooseMachine(ID)
    const { container } = render(MachineSwitcher, { copy: ES })
    answer(503, 'the machine is offline or not paired')
    await apiFetch('api/saved')
    await tick()

    expect(within(container).getByRole('combobox', { name: ES.machineLabel })).toBeTruthy()
    expect(container.textContent).toContain(ES.thisMachine)
    expect(container.textContent).toContain(ES.machineOffline)
  })
})

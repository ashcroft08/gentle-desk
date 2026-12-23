// The paired-machines card of Settings › Phone (phone-hub T5c, S1-S3): the
// machine rows with online/last seen/remove, and the Add machine form.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { phoneHubCopy } from './phone-hub-copy'
import PhoneHubMachinesCard from './PhoneHubMachinesCard.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const NOW = Date.UTC(2026, 0, 1, 12, 0, 0)
const EN = phoneHubCopy('en')
const ES = phoneHubCopy('es')

afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

beforeEach(() => {
  resetTauriMock()
  vi.useFakeTimers()
  vi.setSystemTime(NOW)
  setLanguage('en')
  setHandler('dispatch_intent', () => ({}))
})

function view(machines: PhoneView['hub_machines']): PhoneView {
  return {
    on: false,
    running: false,
    port: 47480,
    prefix: null,
    command: null,
    address: null,
    listening: [],
    tailnet: { type: 'Unread' },
    published: false,
    notice: null,
    push: false,
    push_devices: [],
    hub_machines: machines,
  }
}

function sent(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent)
    .filter((intent) => (intent as { type: string }).type !== 'SetLanguage')
}

function draw(phone: PhoneView): HTMLElement {
  return render(PhoneHubMachinesCard, { props: { phone } }).container
}

describe('the paired machines card', () => {
  it('renders each machine with online or offline last seen and dispatches Remove by id', async () => {
    const panel = draw(
      view([
        {
          id: 'm1',
          name: 'Laptop',
          base_url: 'https://laptop.tail.ts.net',
          online: true,
          last_seen: NOW / 1000,
        },
        {
          id: 'm2',
          name: 'Desktop',
          base_url: 'https://desktop.tail.ts.net',
          online: false,
          last_seen: NOW / 1000 - 120,
        },
      ]),
    )

    expect(panel.textContent).toContain('Laptop')
    expect(panel.textContent).toContain('https://laptop.tail.ts.net')
    expect(panel.textContent).toContain(EN.online)
    expect(panel.textContent).toContain('Desktop')
    expect(panel.textContent).toContain(EN.offline)
    expect(panel.textContent).toContain(EN.lastSeen('2m'))
    expect(panel.textContent).toContain(EN.hubHint)
    expect(EN.hubHint).toContain('notifications')

    const removes = within(panel).getAllByRole('button', { name: EN.removeMachine })
    expect(removes).toHaveLength(2)
    await fireEvent.click(removes[1])
    await tick()

    expect(sent()).toEqual([{ type: 'RemoveHubMachine', data: { id: 'm2' } }])
  })

  it('shows an honest empty line when no machine is paired', () => {
    const panel = draw(view([]))

    expect(panel.textContent).toContain(EN.emptyMachines)
    expect(within(panel).queryByRole('button', { name: EN.removeMachine })).toBeNull()
  })

  it('keeps Add disabled while any field is blank and dispatches the exact payload', async () => {
    const panel = draw(view([]))
    const name = within(panel).getByLabelText(EN.nameLabel)
    const base = within(panel).getByLabelText(EN.baseUrlLabel)
    const token = within(panel).getByLabelText(EN.tokenLabel)
    const add = within(panel).getByRole('button', { name: EN.addMachine }) as HTMLButtonElement

    expect(add.disabled).toBe(true)

    await fireEvent.input(name, { target: { value: 'Laptop' } })
    await fireEvent.input(base, { target: { value: 'https://laptop.tail.ts.net' } })
    expect(add.disabled).toBe(true)

    await fireEvent.input(token, { target: { value: '   ' } })
    expect(add.disabled).toBe(true)

    await fireEvent.input(token, { target: { value: 'b'.repeat(64) } })
    expect(add.disabled).toBe(false)

    await fireEvent.click(add)
    await tick()

    expect(sent()).toEqual([
      {
        type: 'AddHubMachine',
        data: {
          name: 'Laptop',
          base_url: 'https://laptop.tail.ts.net',
          token: 'b'.repeat(64),
        },
      },
    ])
  })

  it('renders the card in Spanish too', () => {
    setLanguage('es')
    const panel = draw(
      view([
        {
          id: 'm1',
          name: 'Laptop',
          base_url: 'https://laptop.tail.ts.net',
          online: false,
          last_seen: null,
        },
      ]),
    )

    expect(panel.textContent).toContain(ES.hubTitle)
    expect(panel.textContent).toContain(ES.offline)
    expect(panel.textContent).toContain(ES.neverSeen)
    expect(within(panel).getByLabelText(ES.nameLabel)).toBeTruthy()
    expect(within(panel).getByRole('button', { name: ES.addMachine })).toBeTruthy()
  })
})

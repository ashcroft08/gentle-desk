// The hub/agent card of Settings › Phone (phone-hub T5c, S1-S3): the agent
// pairing token lifecycle and the hub path this computer has to publish.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { phoneHubCopy } from './phone-hub-copy'
import PhoneHubAgentCard from './PhoneHubAgentCard.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const PORT = 47480
const PREFIX = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef'
const COMMAND = `tailscale serve --bg http://127.0.0.1:${PORT}/${PREFIX}`
const TOKEN = 'a'.repeat(64)
const CLIENT_URL = 'https://pc.tail.ts.net/hub-events/v1/moment'
const EN = phoneHubCopy('en')
const ES = phoneHubCopy('es')

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
  setHandler('dispatch_intent', () => ({}))
})

function view(over: Partial<PhoneView> = {}): PhoneView {
  return {
    on: true,
    running: true,
    port: PORT,
    prefix: PREFIX,
    command: COMMAND,
    address: 'https://pc.tail.ts.net/',
    listening: [`127.0.0.1:${PORT}`],
    tailnet: { type: 'Ready', data: { machine: 'pc.tail.ts.net', owner_verified: true } },
    published: false,
    notice: null,
    push: false,
    push_devices: [],
    ...over,
  }
}

function sent(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent)
    .filter((intent) => (intent as { type: string }).type !== 'SetLanguage')
}

function draw(phone: PhoneView): HTMLElement {
  return render(PhoneHubAgentCard, { props: { phone } }).container
}

describe('the hub agent card', () => {
  it('offers Generate when no token exists and dispatches the exact intent', async () => {
    const panel = draw(view())
    const button = within(panel).getByRole('button', { name: EN.generateToken })

    await fireEvent.click(button)
    await tick()

    expect(sent()).toEqual([{ type: 'GenerateHubAgentToken' }])
  })

  it('shows the token, the hint and Clear, and dispatches ClearHubAgentToken', async () => {
    const panel = draw(view({ hub_agent_token: TOKEN }))

    expect(panel.textContent).toContain(TOKEN)
    expect(panel.textContent).toContain(EN.tokenHint)
    await fireEvent.click(within(panel).getByRole('button', { name: EN.clearToken }))
    await tick()

    expect(sent()).toEqual([{ type: 'ClearHubAgentToken' }])
  })

  it('shows the exact /hub/v1 serve line with the port the phone settings already hold', () => {
    const panel = draw(view())

    expect(panel.textContent).toContain(
      `tailscale serve --bg --set-path /hub/v1 http://127.0.0.1:${PORT}/hub/v1`,
    )
  })

  it('shows only the path without inventing a port when no serve line exists yet', () => {
    const panel = draw(view({ command: null, running: false, on: false, port: PORT }))

    expect(panel.textContent).toContain('/hub/v1')
    expect(panel.textContent).not.toContain('127.0.0.1')
    expect(panel.textContent).not.toContain(`tailscale serve --bg --set-path`)
  })

  it('saves the trimmed hub events URL through SaveHubClient', async () => {
    const panel = draw(view())
    const input = within(panel).getByLabelText(EN.clientUrlLabel) as HTMLInputElement
    const save = within(panel).getByRole('button', { name: EN.saveClient }) as HTMLButtonElement

    expect(save.disabled).toBe(true)
    await fireEvent.input(input, { target: { value: ` ${CLIENT_URL} ` } })
    expect(save.disabled).toBe(false)
    await fireEvent.click(save)
    await tick()

    expect(sent()).toEqual([
      { type: 'SaveHubClient', data: { events_url: CLIENT_URL } },
    ])
  })

  it('shows the configured URL and dispatches ClearHubClient', async () => {
    const panel = draw(
      view({ hub_client_connected: true, hub_client_url: CLIENT_URL }),
    )

    expect(
      (within(panel).getByLabelText(EN.clientUrlLabel) as HTMLInputElement).value,
    ).toBe(CLIENT_URL)
    expect(panel.textContent).toContain(EN.clientConnected)
    await fireEvent.click(
      within(panel).getByRole('button', { name: EN.clearClient }),
    )
    await tick()

    expect(sent()).toEqual([{ type: 'ClearHubClient' }])
  })

  it('renders the card and hub client fields in Spanish too', () => {
    setLanguage('es')
    const panel = draw(view({ hub_agent_token: TOKEN }))

    expect(panel.textContent).toContain(ES.agentTitle)
    expect(panel.textContent).toContain(ES.tokenHint)
    expect(panel.textContent).toContain(ES.clientTitle)
    expect(within(panel).getByLabelText(ES.clientUrlLabel)).toBeTruthy()
    expect(within(panel).getByRole('button', { name: ES.clearToken })).toBeTruthy()
    expect(within(panel).getByRole('button', { name: ES.saveClient })).toBeTruthy()
  })
})

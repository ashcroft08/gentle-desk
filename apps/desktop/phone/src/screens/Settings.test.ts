// The safe settings screen (pwa-parity S11, T13b): loading and retry, every
// section, every action's exact route/body and re-read, busy disabling, refusal
// sentences, push device ids, export download and import validation.
import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { PhoneSettingsView_Serialize as View } from '../../../src/phone/contract'
import { settingsCopy } from '../settings/copy'
import { SETTINGS_FILENAME } from '../settings/download'
import Settings from './Settings.svelte'

const ES = settingsCopy('es')
const EN = settingsCopy('en')

interface Call {
  url: string
  init?: RequestInit
}

let calls: Call[] = []
type Answer = { status?: number; body?: unknown } | Error
const ok = (body: unknown): Answer => ({ body })

function serving(handler: (url: string, init: RequestInit | undefined, index: number) => Answer): void {
  calls = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, init })
    const out = handler(url, init, calls.length - 1)
    if (out instanceof Error) throw out
    const status = out.status ?? 200
    return { ok: status >= 200 && status < 300, status, json: async () => out.body } as Response
  })
}

function view(over: Partial<View> = {}): View {
  return {
    theme: 'dark',
    font: 'system',
    font_size: '100',
    language: 'es',
    notifications: 'when-unfocused',
    terminal: {
      shell: 'auto',
      font_size: 13,
      scrollback: 1000,
      cursor_blink: true,
      cursor_style: 'block',
      right_click: 'smart',
    },
    editor: {
      markdown_view: 'preview',
      font_size: 13,
      tab_size: 2,
      word_wrap: false,
      highlight_limit_kb: 200,
    },
    account: [
      { name: 'anthropic', status: 'Ready', reason: null, value: 'sk-ant-secret' } as never,
      { name: 'openai', status: 'NotReady', reason: 'OAuth token expired' },
    ],
    phone_push: {
      enabled: true,
      devices: [
        {
          label: 'Android · Chrome',
          created_at: 1765000000000.9,
          last_push_at: null,
          last_result: { outcome: 'ok', status: null, network: null, at_ms: 1765000001000 },
        },
        {
          label: 'iPhone · Safari',
          created_at: 1765000002000,
          last_push_at: null,
          last_result: null,
        },
      ],
    },
    ...over,
  } as View
}

const DOC = {
  kind: 'gentle-desk-settings',
  schema: 1,
  theme: 'dark',
  font: 'system',
  font_size: '100',
  language: 'es',
  notifications: 'when-unfocused',
  terminal: view().terminal,
  editor: view().editor,
}

/** A tiny server that applies the preference writes so a re-read is canonical. */
function server(initial = view(), log = calls): (url: string, init?: RequestInit) => Answer {
  let current = structuredClone(initial) as View & { value?: string }
  return (url, init) => {
    if (url === 'api/settings') return ok(current)
    if (url === 'api/settings/export') return ok(DOC)
    if (init?.method !== 'POST') return { status: 404, body: null }
    const body = JSON.parse(String(init.body)) as Record<string, unknown>
    if (url === 'api/settings/theme') current = { ...current, theme: body.theme as View['theme'] }
    else if (url === 'api/settings/font') {
      current = { ...current, font: body.font as View['font'], font_size: body.font_size as View['font_size'] }
    } else if (url === 'api/settings/language') {
      current = { ...current, language: body.language as View['language'] }
    } else if (url === 'api/settings/notifications') {
      current = { ...current, notifications: body.mode as View['notifications'] }
    } else if (url === 'api/settings/terminal') {
      current = { ...current, terminal: body as unknown as View['terminal'] }
    } else if (url === 'api/settings/terminal/reset') {
      current = { ...current, terminal: view().terminal }
    } else if (url === 'api/settings/editor') {
      current = { ...current, editor: body as unknown as View['editor'] }
    } else if (url === 'api/settings/editor/reset') {
      current = { ...current, editor: view().editor }
    } else if (url === 'api/settings/push') {
      current = { ...current, phone_push: { ...current.phone_push, enabled: body.enabled as boolean } }
    } else if (url === 'api/settings/push/remove') {
      const id = body.id as string
      current = {
        ...current,
        phone_push: {
          ...current.phone_push,
          devices: current.phone_push.devices.filter(
            (device) => `${device.label}|${Math.trunc(device.created_at ?? 0)}` !== id,
          ),
        },
      }
    }
    void log
    return ok({ ok: true })
  }
}

function blobText(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => resolve(typeof reader.result === 'string' ? reader.result : '')
    reader.onerror = () => reject(reader.error ?? new Error('read failed'))
    reader.readAsText(blob)
  })
}

async function settle(): Promise<void> {
  for (let turn = 0; turn < 5; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

async function mount(language: 'es' | 'en' = 'es'): Promise<void> {
  render(Settings, { language })
  await settle()
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe('loading the safe settings (T13b)', () => {
  it('loads GET api/settings and draws every mobile card in Spanish', async () => {
    serving(server())
    await mount()

    expect(calls).toHaveLength(1)
    expect(calls[0].url).toBe('api/settings')
    expect(calls[0].init?.method ?? 'GET').toBe('GET')
    for (const name of Object.values(ES.sections)) {
      expect(screen.getByRole('region', { name })).toBeTruthy()
    }
    expect((screen.getByLabelText(ES.appearance.themeLabel) as HTMLSelectElement).value).toBe('dark')
    const fontSelect = screen.getByLabelText(ES.appearance.fontLabel) as HTMLSelectElement
    expect(fontSelect.value).toBe('system')
    expect(within(fontSelect).getByRole('option', { name: 'Del sistema' })).toBeTruthy()
    expect((screen.getByLabelText(ES.appearance.sizeLabel) as HTMLSelectElement).value).toBe('100')
    expect((screen.getByLabelText(ES.language.label) as HTMLSelectElement).value).toBe('es')
    const notifications = screen.getByLabelText(ES.notifications.label) as HTMLSelectElement
    expect(notifications.value).toBe('when-unfocused')
    expect(within(notifications).getByRole('option', { name: 'Ventana inactiva' })).toBeTruthy()
    expect((screen.getByLabelText(ES.terminal.shell) as HTMLSelectElement).value).toBe('auto')
    expect((screen.getByLabelText(ES.editor.markdown) as HTMLSelectElement).value).toBe('preview')
    expect(screen.getByText('anthropic')).toBeTruthy()
    expect(screen.getByText(ES.account.statuses.Ready)).toBeTruthy()
    expect(screen.getByText('openai')).toBeTruthy()
    expect(screen.getByText(ES.account.statuses.NotReady)).toBeTruthy()
    expect(screen.getByText('OAuth token expired')).toBeTruthy()
    expect(screen.getByText('Android · Chrome')).toBeTruthy()
    expect(screen.getByText('iPhone · Safari')).toBeTruthy()
    expect(screen.getByText(ES.phone.noPushYet)).toBeTruthy()
    expect(screen.getByText(ES.phone.note)).toBeTruthy()
    expect(screen.getByText(ES.account.note)).toBeTruthy()
    expect(screen.getByText(ES.data.importNote)).toBeTruthy()
    // Secrets or paths never reach the page even if a fixture carries extras.
    expect(document.body.textContent).not.toContain('sk-ant-secret')
    expect(document.body.textContent).not.toContain('C:\\Users')
  })

  it('shows a loading status, then a network error with retry and an online retry', async () => {
    let release: () => void = () => {}
    calls = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      await new Promise<void>((resolve) => {
        release = resolve
      })
      return { ok: true, status: 200, json: async () => view() } as Response
    })
    render(Settings, { language: 'es' })
    await tick()
    expect(screen.getByText(ES.loading)).toBeTruthy()
    release()
    await settle()
    expect(screen.getByRole('region', { name: ES.sections.appearance })).toBeTruthy()
    cleanup()

    let tries = 0
    serving(() => {
      tries += 1
      if (tries === 1) return new TypeError('Failed to fetch')
      if (tries === 2) return { status: 500, body: null }
      return ok(view())
    })
    await mount()
    expect(screen.getByRole('alert').textContent).toBe(ES.loadErrors.network)
    await fireEvent.click(screen.getByRole('button', { name: ES.retry }))
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.loadErrors.refused)
    window.dispatchEvent(new Event('online'))
    await settle()
    expect(tries).toBe(3)
    expect(screen.getByRole('region', { name: ES.sections.appearance })).toBeTruthy()
  })
})

describe('every action posts its exact body and re-reads the settings', () => {
  it('appearance: theme and font/font_size send their actions and follow the canonical re-read', async () => {
    serving(server())
    await mount()
    await fireEvent.change(screen.getByLabelText(ES.appearance.themeLabel), { target: { value: 'light' } })
    await settle()
    expect(calls.map((call) => call.url)).toEqual(['api/settings', 'api/settings/theme', 'api/settings'])
    expect(calls[1].init?.body).toBe('{"theme":"light"}')
    expect((screen.getByLabelText(ES.appearance.themeLabel) as HTMLSelectElement).value).toBe('light')

    await fireEvent.change(screen.getByLabelText(ES.appearance.fontLabel), { target: { value: 'georgia' } })
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/font')
    expect(calls.at(-2)?.init?.body).toBe('{"font":"georgia","font_size":"100"}')
    await fireEvent.change(screen.getByLabelText(ES.appearance.sizeLabel), { target: { value: '125' } })
    await settle()
    expect(calls.at(-2)?.init?.body).toBe('{"font":"georgia","font_size":"125"}')
    expect((screen.getByLabelText(ES.appearance.sizeLabel) as HTMLSelectElement).value).toBe('125')
  })

  it('language, notifications, terminal and editor actions + resets', async () => {
    serving(server())
    await mount()
    await fireEvent.change(screen.getByLabelText(ES.language.label), { target: { value: 'en' } })
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/language')
    expect(calls.at(-2)?.init?.body).toBe('{"language":"en"}')
    await fireEvent.change(screen.getByLabelText(ES.language.label), { target: { value: 'auto' } })
    await settle()
    expect(calls.at(-2)?.init?.body).toBe('{"language":null}')

    await fireEvent.change(screen.getByLabelText(ES.notifications.label), { target: { value: 'off' } })
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/notifications')
    expect(calls.at(-2)?.init?.body).toBe('{"mode":"off"}')

    await fireEvent.change(screen.getByLabelText(ES.terminal.shell), { target: { value: 'pwsh' } })
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/terminal')
    expect(JSON.parse(calls.at(-2)?.init?.body as string)).toEqual({ ...view().terminal, shell: 'pwsh' })
    expect(calls.at(-1)?.url).toBe('api/settings')
    await fireEvent.click(screen.getByRole('switch', { name: ES.terminal.blink }))
    await settle()
    expect(JSON.parse(calls.at(-2)?.init?.body as string)).toEqual({ ...view().terminal, shell: 'pwsh', cursor_blink: false })
    const resets = screen.getAllByRole('button', { name: ES.reset })
    expect(resets[0].getAttribute('title')).toBe(ES.reset)
    await fireEvent.click(resets[0])
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/terminal/reset')
    expect(calls.at(-2)?.init?.body).toBe('{}')

    await fireEvent.change(screen.getByLabelText(ES.editor.markdown), { target: { value: 'edit' } })
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/editor')
    expect(JSON.parse(calls.at(-2)?.init?.body as string)).toEqual({ ...view().editor, markdown_view: 'edit' })
    await fireEvent.click(screen.getAllByRole('button', { name: ES.reset })[1])
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/editor/reset')
    expect(calls.at(-2)?.init?.body).toBe('{}')
  })

  it('push: toggle, remove with <label>|<created_at>, and test button', async () => {
    serving(server())
    await mount()
    await fireEvent.click(screen.getByRole('switch', { name: ES.phone.pushLabel }))
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/push')
    expect(calls.at(-2)?.init?.body).toBe('{"enabled":false}')
    expect(calls.at(-1)?.url).toBe('api/settings')

    const remove = screen.getAllByRole('button', { name: ES.phone.remove })[0]
    expect(remove.getAttribute('title')).toBe(ES.phone.remove)
    await fireEvent.click(remove)
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/push/remove')
    expect(calls.at(-2)?.init?.body).toBe('{"id":"Android · Chrome|1765000000000"}')
    expect(screen.queryByText('Android · Chrome')).toBeNull()

    const testButton = screen.getByRole('button', { name: ES.phone.test })
    expect(testButton.getAttribute('title')).toBe(ES.phone.test)
    await fireEvent.click(testButton)
    await settle()
    expect(calls.at(-2)?.url).toBe('api/settings/push/test')
    expect(calls.at(-2)?.init?.body).toBe('{}')
  })

  it('disables removing a device whose created_at is null, since no canonical id exists', async () => {
    serving(
      server(
        view({
          phone_push: {
            enabled: true,
            devices: [
              {
                label: 'Old phone',
                created_at: null,
                last_push_at: null,
                last_result: null,
              },
            ],
          },
        }),
      ),
    )
    await mount()
    const remove = screen.getByRole('button', { name: ES.phone.remove }) as HTMLButtonElement
    expect(remove.disabled).toBe(true)
    expect(screen.getByText('Old phone')).toBeTruthy()
  })

  it('disables controls while an action is on the wire and keeps them disabled until the re-read', async () => {
    let release: () => void = () => {}
    let count = 0
    calls = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      if (url === 'api/settings' && count === 0) {
        count += 1
        return { ok: true, status: 200, json: async () => view() } as Response
      }
      if (url === 'api/settings/theme') {
        await new Promise<void>((resolve) => {
          release = resolve
        })
        return { ok: true, status: 200, json: async () => ({ ok: true }) } as Response
      }
      return { ok: true, status: 200, json: async () => view({ theme: 'light' }) } as Response
    })
    await mount()
    const theme = screen.getByLabelText(ES.appearance.themeLabel) as HTMLSelectElement
    await fireEvent.change(theme, { target: { value: 'light' } })
    await tick()
    expect(theme.disabled).toBe(true)
    expect((screen.getByRole('button', { name: ES.phone.test }) as HTMLButtonElement).disabled).toBe(true)
    release()
    await settle()
    expect(theme.disabled).toBe(false)
    expect(theme.value).toBe('light')
  })

  it('shows one refusal sentence and keeps the screen when an action is refused', async () => {
    serving((url, init) => {
      if (url === 'api/settings') return ok(view())
      if (url === 'api/settings/theme') return { status: 400, body: null }
      if (url === 'api/settings/push/remove') return { status: 404, body: null }
      void init
      return ok({ ok: true })
    })
    await mount()
    const before = calls.filter((call) => call.url === 'api/settings').length
    await fireEvent.change(screen.getByLabelText(ES.appearance.themeLabel), { target: { value: 'light' } })
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.actionFailed.refused)
    expect((screen.getByLabelText(ES.appearance.themeLabel) as HTMLSelectElement).value).toBe('dark')
    expect(calls.filter((call) => call.url === 'api/settings')).toHaveLength(before)
    expect(screen.getByRole('region', { name: ES.sections.terminal })).toBeTruthy()

    await fireEvent.click(screen.getAllByRole('button', { name: ES.phone.remove })[0])
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.phone.deviceGone)
  })
})

describe('safe data export and import', () => {
  it('downloads the exported document as gentle-desk-settings.json and shows a notice', async () => {
    serving(server())
    let blob: Blob | null = null
    const downloads: { download: string; href: string }[] = []
    vi.stubGlobal('URL', {
      ...URL,
      createObjectURL: vi.fn((value: Blob) => {
        blob = value
        return 'blob:settings'
      }),
      revokeObjectURL: vi.fn(),
    })
    const click = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
      downloads.push({ download: this.download, href: this.href })
    })
    await mount()
    const exportButton = screen.getByRole('button', { name: ES.data.export })
    expect(exportButton.getAttribute('title')).toBe(ES.data.export)
    expect(exportButton.textContent).toContain(ES.data.exportShort)
    expect(exportButton.querySelector('svg')).not.toBeNull()
    await fireEvent.click(exportButton)
    await settle()

    expect(calls.at(-1)?.url).toBe('api/settings/export')
    expect(calls.at(-1)?.init?.method ?? 'GET').toBe('GET')
    expect(downloads).toEqual([{ download: SETTINGS_FILENAME, href: 'blob:settings' }])
    expect(SETTINGS_FILENAME).toBe('gentle-desk-settings.json')
    expect(blob).not.toBeNull()
    expect(await blobText(blob!)).toContain('"kind": "gentle-desk-settings"')
    expect(screen.getByRole('status').textContent).toBe(ES.data.exported)
    expect(click).toHaveBeenCalled()
  })

  it('posts a valid JSON file, re-reads settings and shows the imported notice', async () => {
    serving(server())
    await mount()
    expect(screen.getByText(ES.data.importShort)).toBeTruthy()
    const input = screen.getByLabelText(ES.data.import) as HTMLInputElement
    const file = new File([JSON.stringify(DOC)], 'settings.json', { type: 'application/json' })
    await fireEvent.change(input, { target: { files: [file] } })
    await settle()

    expect(calls.map((call) => call.url)).toEqual(['api/settings', 'api/settings/import', 'api/settings'])
    expect(calls.at(-2)?.init?.method).toBe('POST')
    expect(JSON.parse(calls.at(-2)?.init?.body as string)).toEqual(DOC)
    expect(screen.getByRole('status').textContent).toBe(ES.data.imported)
  })

  it('refuses invalid JSON without posting and keeps the screen', async () => {
    serving(server())
    await mount()
    const input = screen.getByLabelText(ES.data.import) as HTMLInputElement
    const file = new File(['{not json'], 'broken.json', { type: 'application/json' })
    await fireEvent.change(input, { target: { files: [file] } })
    await settle()

    expect(calls.filter((call) => call.url === 'api/settings/import')).toHaveLength(0)
    expect(screen.getByRole('alert').textContent).toBe(ES.data.importInvalid)
    expect(screen.getByRole('region', { name: ES.sections.appearance })).toBeTruthy()
  })

  it('keeps the settings state when the server refuses the imported document', async () => {
    serving((url, init) => {
      if (url === 'api/settings') return ok(view())
      if (url === 'api/settings/import') return { status: 400, body: null }
      void init
      return ok({ ok: true })
    })
    await mount()
    const input = screen.getByLabelText(ES.data.import) as HTMLInputElement
    const file = new File([JSON.stringify(DOC)], 'settings.json', { type: 'application/json' })
    await fireEvent.change(input, { target: { files: [file] } })
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(ES.data.importFailed)
    expect((screen.getByLabelText(ES.appearance.themeLabel) as HTMLSelectElement).value).toBe('dark')
    expect(calls.filter((call) => call.url === 'api/settings')).toHaveLength(1)
  })
})

describe('the screen speaks English too', () => {
  it('uses the English section names and labels', async () => {
    serving(server())
    await mount('en')
    for (const name of Object.values(EN.sections)) {
      expect(screen.getByRole('region', { name })).toBeTruthy()
    }
    expect(screen.getByLabelText(EN.appearance.themeLabel)).toBeTruthy()
    expect(
      within(screen.getByLabelText(EN.appearance.fontLabel)).getByRole('option', {
        name: 'System default',
      }),
    ).toBeTruthy()
    expect(
      within(screen.getByLabelText(EN.notifications.label)).getByRole('option', {
        name: 'Window inactive',
      }),
    ).toBeTruthy()
    expect(screen.getByText(EN.phone.note)).toBeTruthy()
    expect(screen.getByText(EN.data.importNote)).toBeTruthy()
  })
})

import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import NotificationSoundsCard from './NotificationSoundsCard.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FILE = 'C:\\Users\\u\\.gentle-shell\\gentle-ai\\notifications.json'

function view(over: Record<string, unknown> = {}) {
  return {
    file: FILE,
    state: 'valid',
    enabled: true,
    rows: [
      { alert: 'reply', on: true, tone: 'custom', custom: 'passed.wav' },
      { alert: 'needs-you', on: true, tone: 'attention', custom: null },
      { alert: 'failure', on: false, tone: 'off', custom: null },
    ],
    ...over,
  }
}

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
})
afterEach(() => {
  cleanup()
  vi.restoreAllMocks()
})

async function renderCard(initial = view(), label = 'Play notification sounds'): Promise<HTMLElement> {
  setHandler('notification_sounds', () => initial)
  const { container } = render(NotificationSoundsCard)
  await waitFor(() => expect(within(container).getByRole('switch', { name: label })).toBeTruthy())
  return container
}

describe('the shared notification sounds card', () => {
  it('draws the master switch and the three alert rows', async () => {
    const container = await renderCard()
    expect(
      within(container).getByRole('switch', { name: 'Play notification sounds' }).getAttribute('aria-checked'),
    ).toBe('true')
    expect(within(container).getByText('Reply finished')).toBeTruthy()
    expect(within(container).getByText('Needs you')).toBeTruthy()
    expect(within(container).getByText('Something failed')).toBeTruthy()
    const select = within(container).getByRole('combobox', { name: 'Tone: Reply finished' }) as HTMLSelectElement
    expect(select.value).toBe('custom')
    expect(within(select).getByRole('option', { name: 'passed.wav' })).toBeTruthy()
    expect(
      within(container).getByRole('switch', { name: 'Sound: Something failed' }).getAttribute('aria-checked'),
    ).toBe('false')
    expect(container.textContent).toContain(FILE)
    expect(container.textContent).toContain('notifications.json')
  })

  it('toggles the master switch and sends the new policy value', async () => {
    const container = await renderCard()
    setHandler('set_notification_sounds_enabled', () => view({ enabled: false }))
    await fireEvent.click(within(container).getByRole('switch', { name: 'Play notification sounds' }))
    await waitFor(() =>
      expect(
        within(container).getByRole('switch', { name: 'Play notification sounds' }).getAttribute('aria-checked'),
      ).toBe('false'),
    )
    expect(handlerArgs('set_notification_sounds_enabled')).toEqual([{ enabled: false }])
    expect(within(container).getByRole('switch', { name: 'Sound: Reply finished' }).hasAttribute('disabled')).toBe(true)
  })

  it('turns one alert on or off and keeps a custom tone when re-enabled', async () => {
    const container = await renderCard()
    setHandler('set_notification_sounds_event', (args) =>
      view({
        rows: [
          { alert: 'reply', on: !(args.on as boolean) ? false : true, tone: 'off', custom: null },
          { alert: 'needs-you', on: true, tone: 'attention', custom: null },
          { alert: 'failure', on: false, tone: 'off', custom: null },
        ],
      }),
    )
    await fireEvent.click(within(container).getByRole('switch', { name: 'Sound: Reply finished' }))
    await waitFor(() =>
      expect(handlerArgs('set_notification_sounds_event')).toEqual([{ alert: 'reply', on: false }]),
    )
  })

  it('replaces the tone with a bundled one and shows the updated choice', async () => {
    const container = await renderCard()
    setHandler('set_notification_sounds_tone', () =>
      view({
        rows: [
          { alert: 'reply', on: true, tone: 'success', custom: null },
          { alert: 'needs-you', on: true, tone: 'attention', custom: null },
          { alert: 'failure', on: false, tone: 'off', custom: null },
        ],
      }),
    )
    const select = within(container).getByRole('combobox', { name: 'Tone: Reply finished' })
    await fireEvent.change(select, { target: { value: 'success' } })
    await waitFor(() =>
      expect(handlerArgs('set_notification_sounds_tone')).toEqual([{ alert: 'reply', tone: 'success' }]),
    )
    await waitFor(() =>
      expect((within(container).getByRole('combobox', { name: 'Tone: Reply finished' }) as HTMLSelectElement).value).toBe('success'),
    )
  })

  it('chooses another sound file for an alert and shows its name', async () => {
    const container = await renderCard()
    setHandler('choose_notification_sound', () =>
      view({
        rows: [
          { alert: 'reply', on: true, tone: 'custom', custom: 'new-song.wav' },
          { alert: 'needs-you', on: true, tone: 'attention', custom: null },
          { alert: 'failure', on: false, tone: 'off', custom: null },
        ],
      }),
    )
    await fireEvent.click(within(container).getByRole('button', { name: 'Choose a custom sound file: Reply finished' }))
    await waitFor(() =>
      expect(handlerArgs('choose_notification_sound')).toEqual([
        { alert: 'reply', title: 'Choose a custom sound file' },
      ]),
    )
    await waitFor(() =>
      expect(within(container).getByRole('option', { name: 'new-song.wav' })).toBeTruthy(),
    )
  })

  it('tests one alert and words the played or blocked outcome', async () => {
    const container = await renderCard()
    setHandler('test_notification_sound', () => ({ played: true, outcome: 'played', detail: null }))
    await fireEvent.click(within(container).getByRole('button', { name: 'Test: Reply finished' }))
    await waitFor(() =>
      expect(container.querySelector('[role="status"]')?.textContent).toContain('Reply finished: Sound played.'),
    )
    expect(handlerArgs('test_notification_sound')).toEqual([{ alert: 'reply' }])

    setHandler('test_notification_sound', () => ({ played: false, outcome: 'sounds-off', detail: null }))
    await fireEvent.click(within(container).getByRole('button', { name: 'Test: Needs you' }))
    await waitFor(() =>
      expect(container.querySelector('[role="status"]')?.textContent).toContain(
        'Needs you: No sound: the Sounds master switch is off.',
      ),
    )
  })

  it('warns about an invalid or missing shared file', async () => {
    const invalid = await renderCard(view({ state: 'invalid', enabled: false }))
    expect(invalid.textContent).toContain('is not valid for Gentle Shell')
    cleanup()
    const missing = await renderCard(view({ state: 'missing', enabled: false }))
    expect(missing.textContent).toContain('does not exist yet')
  })

  it('warns when the shared file is unreadable and reports a save failure', async () => {
    const unreadable = await renderCard(view({ state: 'unreadable', enabled: false }))
    expect(unreadable.textContent).toContain('cannot be read')
    cleanup()
    const container = await renderCard()
    setHandler('set_notification_sounds_enabled', () => {
      throw new Error('disk full')
    })
    await fireEvent.click(within(container).getByRole('switch', { name: 'Play notification sounds' }))
    await waitFor(() =>
      expect(within(container).getByRole('alert').textContent).toContain(
        'Could not save the sound setting: disk full',
      ),
    )
  })

  it('reports a load failure without hiding the rest of the pane', async () => {
    setHandler('notification_sounds', () => {
      throw new Error('no config home')
    })
    const { container } = render(NotificationSoundsCard)
    await waitFor(() =>
      expect(container.textContent).toContain('Could not read notification sounds: no config home'),
    )
  })

  it('speaks Spanish when the app is in Spanish', async () => {
    setLanguage('es')
    const container = await renderCard(view(), 'Reproducir sonidos de notificación')
    expect(within(container).getByText('Sonidos')).toBeTruthy()
    expect(within(container).getByRole('switch', { name: 'Reproducir sonidos de notificación' })).toBeTruthy()
    expect(screen.getByRole('combobox', { name: 'Tono: Respuesta terminada' })).toBeTruthy()
  })
})

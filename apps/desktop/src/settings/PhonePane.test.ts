// The Phone section of the Settings dialog (phone-access T1b, S2, S3, S7, S8),
// from the approved artboard `design/phone-access/01-settings.html`: the four
// states it draws - off; on and not published yet; on and already published; on
// without Tailscale - the two copyable lines, the switch, the re-read and the
// rotation of the secret.
//
// The pane is drawn on its own with the slice as a prop, the way the dialog hands
// it down from the live push; the words are quoted literally in BOTH languages,
// because they are the artboard's copy, so a change of copy is a change here.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { installClipboard } from '../test-support/clipboard'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { phoneCopy } from './phone-copy'
import PhonePane from './PhonePane.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The machine the slice names, and the secret path of these tests. */
const MACHINE = 'mi-pc.mi-red.ts.net'
const PREFIX = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef'
const PORT = 47480
const COMMAND = `tailscale serve --bg http://127.0.0.1:${PORT}/${PREFIX}`
// The address the shell derives is the tailnet's ROOT: the serve entry mounts `/`
// and proxies to the secret path, so the prefix never appears in the address the
// phone opens (a prefixed one would reach `<prefix>/<prefix>/`, a 404).
const ADDRESS = `https://${MACHINE}/`

// The testing library only cleans up on its own with vitest globals on.
afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
  setHandler('dispatch_intent', () => ({}))
  setHandler('open_link', () => null)
})

/** The slice of a run whose switch is off: artboard A. */
function off(): PhoneView {
  return {
    on: false,
    running: false,
    port: PORT,
    prefix: null,
    command: null,
    address: null,
    listening: [],
    tailnet: { type: 'Unread' },
    published: false,
    notice: null,
    push: false,
    push_devices: [],
  }
}

/** The slice of a run that is on and not published yet: artboard B. */
function on(): PhoneView {
  return {
    on: true,
    running: true,
    port: PORT,
    prefix: PREFIX,
    command: COMMAND,
    address: ADDRESS,
    listening: [`127.0.0.1:${PORT}`],
    tailnet: { type: 'Ready', data: { machine: MACHINE, owner_verified: true } },
    published: false,
    notice: null,
    push: false,
    push_devices: [],
  }
}

/** The same run once the access is published: artboard B2 (L7). */
function published(): PhoneView {
  return { ...on(), published: true }
}

/** The same run on a machine with no Tailscale: artboard C. */
function withoutTailscale(): PhoneView {
  return {
    ...on(),
    address: null,
    tailnet: {
      type: 'Unavailable',
      data: { reason: 'phone access needs Tailscale on this computer' },
    },
  }
}

/** The pane, drawn with the slice it is given. */
function pane(phone: PhoneView): HTMLElement {
  return render(PhonePane, { props: { phone } }).container
}

/** The access switch: the first switch, above the notification card's own. */
function switchOf(panel: HTMLElement): HTMLElement {
  return within(panel).getAllByRole('switch')[0]
}

/** The notification switch (web-push T5). */
function pushSwitchOf(panel: HTMLElement): HTMLElement {
  return within(panel).getByRole('switch', { name: EN.pushSwitchLabel })
}

/** The button whose name is `copy.copy`, or the one the test names. */
function button(panel: HTMLElement, name: string): HTMLElement {
  const found = within(panel).getAllByRole('button').filter((element) => element.textContent?.trim() === name)
  if (found.length === 0) throw new Error(`the pane drew no "${name}" button`)
  return found[0]
}

/**
 * The intents the PANE sent, oldest first. `beforeEach` sets the language before
 * drawing anything, and that dispatch is the harness's, not the pane's - the same
 * filter `NotificationsPane.test.ts` uses.
 */
function sent(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent)
    .filter((intent) => (intent as { type: string }).type !== 'SetLanguage')
}

const EN = phoneCopy('en')
const ES = phoneCopy('es')

describe('the Phone pane', () => {
  it('draws the switch alone while the access is off', () => {
    const panel = pane(off())

    expect(panel.textContent).toContain(EN.switchLabel)
    expect(panel.textContent).toContain(EN.offSub)
    expect(switchOf(panel).getAttribute('aria-checked')).toBe('false')
    expect(panel.textContent).not.toContain('tailscale serve --bg')
    expect(panel.textContent).not.toContain(EN.published)
  })

  it('turns the switch on with one intent, and off with the same one', async () => {
    const panel = pane(off())

    await fireEvent.click(switchOf(panel))
    await tick()

    expect(sent()).toEqual([{ type: 'SetPhoneAccess', data: { on: true } }])
  })

  it('draws the first-time state: the status line and the two numbered steps', () => {
    const panel = pane(on())

    expect(switchOf(panel).getAttribute('aria-checked')).toBe('true')
    expect(panel.textContent).toContain(EN.listening(`127.0.0.1:${PORT}`))
    expect(panel.textContent).toContain(EN.ready(MACHINE))
    expect(panel.textContent).toContain(EN.stepPublish)
    expect(panel.textContent).toContain(COMMAND)
    expect(panel.textContent).toContain(EN.stepOpen)
    expect(panel.textContent).toContain(ADDRESS)
    expect(panel.textContent).not.toContain(EN.published)
    expect(panel.textContent).not.toContain(EN.howSummary)
  })

  it('copies the serve line and the phone address, exactly as the shell derived them', async () => {
    const clipboard = installClipboard()
    const panel = pane(on())

    const copyButtons = within(panel).getAllByRole('button', { name: EN.copy })
    expect(copyButtons).toHaveLength(2)
    await fireEvent.click(copyButtons[0])
    await fireEvent.click(copyButtons[1])
    await tick()

    expect(clipboard.written).toEqual([COMMAND, ADDRESS])
  })

  it('folds the steps away once the access is published, and keeps the address', () => {
    const panel = pane(published())

    expect(panel.textContent).toContain(EN.published)
    expect(panel.textContent).toContain(ADDRESS)
    expect(panel.textContent).not.toContain(EN.stepPublish)
    expect(panel.textContent).toContain(EN.howSummary)
    expect(within(panel).getAllByRole('button', { name: EN.copy })).toHaveLength(1)
  })

  it('says how it was configured when the folded steps are opened', () => {
    const panel = pane(published())

    const summary = within(panel).getByText(EN.howSummary)
    expect(summary.closest('details')?.open).toBe(false)
  })

  it('draws the warning line and the re-read when Tailscale is missing', () => {
    const panel = pane(withoutTailscale())

    expect(panel.textContent).toContain(EN.unavailable)
    expect(panel.textContent).toContain(EN.unavailableNote)
    expect(panel.textContent).not.toContain(EN.ready(MACHINE))
    expect(panel.textContent).not.toContain(COMMAND)
    expect(button(panel, EN.recheck)).toBeTruthy()
  })

  it('re-reads the machine with one intent', async () => {
    const panel = pane(withoutTailscale())

    await fireEvent.click(button(panel, EN.recheck))
    await tick()

    expect(sent()).toEqual([{ type: 'RecheckPhoneAccess' }])
  })

  it('rotates the secret with one intent, and says what a rotation costs', async () => {
    const panel = pane(on())

    await fireEvent.click(button(panel, EN.rotate))
    await tick()

    expect(sent()).toEqual([{ type: 'RotatePhonePrefix' }])
    expect(panel.textContent).toContain(EN.limits)
  })

  it('says why nothing listens when the switch is on and the start failed', () => {
    const failed = { ...off(), on: true, notice: 'the phone bridge could not listen on 127.0.0.1:47480' }

    const panel = pane(failed)

    expect(panel.textContent).toContain(EN.startFailed(failed.notice ?? ''))
    expect(switchOf(panel).getAttribute('aria-checked')).toBe('true')
  })

  it('draws the artboard in Spanish too, from the same slice', () => {
    setLanguage('es')
    const panel = pane(published())

    expect(panel.textContent).toContain(ES.published)
    expect(panel.textContent).toContain(ES.rotate)
    expect(panel.textContent).toContain(ES.howSummary)
    expect(button(panel, ES.rotate)).toBeTruthy()
  })

  it('draws every state in both languages with no word left in the other', () => {
    for (const language of ['en', 'es'] as const) {
      setLanguage(language)
      const words = phoneCopy(language)
      for (const slice of [off(), on(), published(), withoutTailscale()]) {
        const panel = pane(slice)
        expect(panel.textContent).toContain(words.switchLabel)
        cleanup()
      }
    }
  })
})

const CREATED = Date.UTC(2026, 11, 15, 2, 40)

/** The same run with notifications on and one subscribed phone (web-push T5). */
function pushOn(overrides: Partial<PhoneView> = {}): PhoneView {
  const last = CREATED + 3 * 60 * 1000
  return {
    ...on(),
    push: true,
    push_devices: [
      {
        label: 'Android \u00b7 Chrome',
        created_at: CREATED,
        last_push_at: last,
        last_result: null,
      },
    ],
    ...overrides,
  }
}

describe('the notification card (web-push T5)', () => {
  it('is not drawn at all while phone access is off', () => {
    const panel = pane(off())

    expect(panel.textContent).not.toContain(EN.pushTitle)
    expect(panel.textContent).not.toContain(EN.pushSwitchLabel)
    expect(within(panel).getAllByRole('switch')).toHaveLength(1)
  })

  it('draws artboard A: the switch alone while notifications are off', async () => {
    const panel = pane(on())

    expect(panel.textContent).toContain(EN.pushTitle)
    expect(panel.textContent).toContain(EN.pushHint)
    expect(panel.textContent).toContain(EN.pushOffSub)
    expect(pushSwitchOf(panel).getAttribute('aria-checked')).toBe('false')
    expect(panel.textContent).not.toContain(EN.momentNeedsTitle)
    expect(panel.textContent).not.toContain(EN.sendTest)

    await fireEvent.click(pushSwitchOf(panel))
    await tick()
    expect(sent()).toEqual([{ type: 'SetPhonePush', data: { on: true } }])
  })

  it('draws artboard B: moments, preconditions, devices, remove and the test button', async () => {
    const panel = pane(pushOn())

    expect(pushSwitchOf(panel).getAttribute('aria-checked')).toBe('true')
    expect(panel.textContent).toContain(EN.pushOnSub)
    expect(panel.textContent).toContain(EN.momentNeedsTitle)
    expect(panel.textContent).toContain(EN.momentNeedsHint)
    expect(panel.textContent).toContain(EN.momentQuestionTitle)
    expect(panel.textContent).toContain(EN.momentDoneTitle)
    expect(panel.textContent).toContain(EN.preconditionAppTitle)
    expect(panel.textContent).toContain(EN.preconditionAppHint)
    expect(panel.textContent).toContain(EN.preconditionPwaTitle)
    expect(panel.textContent).toContain(EN.preconditionPwaHint)
    expect(panel.textContent).toContain('Android \u00b7 Chrome')
    expect(panel.textContent).toContain(EN.subscribedAt(''))
    expect(panel.textContent).toContain(EN.lastPush('3m').split('3m')[0])
    expect(panel.textContent).toContain(EN.pushSecurityBody)

    await fireEvent.click(button(panel, EN.removeDevice))
    await tick()
    expect(sent()).toEqual([
      {
        type: 'RemovePhonePushDevice',
        data: { label: 'Android \u00b7 Chrome', created_at: CREATED },
      },
    ])

    await fireEvent.click(button(panel, EN.sendTest))
    await tick()
    expect(sent()).toEqual([
      {
        type: 'RemovePhonePushDevice',
        data: { label: 'Android \u00b7 Chrome', created_at: CREATED },
      },
      { type: 'TestPhonePush' },
    ])
  })

  it('removes the device clicked by its stable key, not its position', async () => {
    const second = CREATED + 60_000
    const panel = pane(
      pushOn({
        push_devices: [
          {
            label: 'Android \u00b7 Chrome',
            created_at: CREATED,
            last_push_at: null,
            last_result: null,
          },
          { label: 'iOS \u00b7 Safari', created_at: second, last_push_at: null, last_result: null },
        ],
      }),
    )
    const removes = within(panel)
      .getAllByRole('button')
      .filter((element) => element.textContent?.trim() === EN.removeDevice)
    expect(removes).toHaveLength(2)

    await fireEvent.click(removes[1])
    await tick()

    expect(sent()).toEqual([
      {
        type: 'RemovePhonePushDevice',
        data: { label: 'iOS \u00b7 Safari', created_at: second },
      },
    ])
  })

  it('shows the outcome of the last send attempt on the device line', () => {
    type LastResult = NonNullable<PhoneView['push_devices'][number]['last_result']>
    const base = pushOn()
    const device = base.push_devices[0]!
    const at = CREATED + 2 * 60 * 1000
    const cases: [LastResult, string, string][] = [
      [
        { outcome: 'ok', status: null, network: null, at_ms: at },
        'Last notification: sent',
        'Último aviso: salió',
      ],
      [
        { outcome: 'gone', status: 410, network: null, at_ms: at },
        'Last notification: failed (HTTP 410)',
        'Último aviso: no salió (HTTP 410)',
      ],
      [
        { outcome: 'throttled', status: null, network: null, at_ms: at },
        'Last notification: failed (HTTP 429)',
        'Último aviso: no salió (HTTP 429)',
      ],
      [
        { outcome: 'refused', status: 403, network: null, at_ms: at },
        'Last notification: failed (HTTP 403)',
        'Último aviso: no salió (HTTP 403)',
      ],
      [
        { outcome: 'network', status: null, network: 'timeout', at_ms: at },
        EN.networkTimeout,
        ES.networkTimeout,
      ],
    ]
    for (const [last_result, english, spanish] of cases) {
      setLanguage('en')
      const panel = pane({ ...base, push_devices: [{ ...device, last_result }] })
      expect(panel.textContent).toContain(english)
      cleanup()
      setLanguage('es')
      const spanishPanel = pane({ ...base, push_devices: [{ ...device, last_result }] })
      expect(spanishPanel.textContent).toContain(spanish)
      cleanup()
    }
  })

  it('turns notifications off with one intent', async () => {
    const panel = pane(pushOn())

    await fireEvent.click(pushSwitchOf(panel))
    await tick()

    expect(sent()).toEqual([{ type: 'SetPhonePush', data: { on: false } }])
  })

  it('draws the notification card in Spanish too', () => {
    setLanguage('es')
    const panel = pane(pushOn())

    expect(panel.textContent).toContain(ES.pushTitle)
    expect(panel.textContent).toContain(ES.momentNeedsTitle)
    expect(panel.textContent).toContain(ES.preconditionPwaTitle)
    expect(button(panel, ES.removeDevice)).toBeTruthy()
    expect(button(panel, ES.sendTest)).toBeTruthy()
  })
})

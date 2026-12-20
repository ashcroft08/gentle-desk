// The thin bridge to the shared Gentle Shell notification sound commands
// (notification-sounds T3): read the policy, change it, test one alert and ask
// the shell to play a real alert's sound. A refusal becomes a value the page
// words itself; nothing is thrown back at the view.
import {
  commands,
  type NotificationAlert,
  type NotificationBuiltInTone,
  type NotificationSoundsView,
  type NotificationTestView,
} from '../contract/bindings'

export type NotificationSoundsResult =
  | { ok: true; view: NotificationSoundsView }
  | { ok: false; reason: string }

export type NotificationTestResult =
  | { ok: true; result: NotificationTestView }
  | { ok: false; reason: string }

function reasonOf(error: unknown): string {
  return typeof error === 'string' ? error : error instanceof Error ? error.message : String(error)
}

async function soundsCall(
  run: () => Promise<{ status: 'ok'; data: NotificationSoundsView } | { status: 'error'; error: string }>,
): Promise<NotificationSoundsResult> {
  try {
    const answer = await run()
    return answer.status === 'ok' ? { ok: true, view: answer.data } : { ok: false, reason: answer.error }
  } catch (error) {
    return { ok: false, reason: reasonOf(error) }
  }
}

/** The shared notifications.json policy as the Settings pane draws it. */
export function notificationSounds(): Promise<NotificationSoundsResult> {
  return soundsCall(() => commands.notificationSounds())
}

/** Sets the master Sounds switch. */
export function setNotificationSoundsEnabled(enabled: boolean): Promise<NotificationSoundsResult> {
  return soundsCall(() => commands.setNotificationSoundsEnabled(enabled))
}

/** Turns one alert's sound on or off. */
export function setNotificationSoundsEvent(
  alert: NotificationAlert,
  on: boolean,
): Promise<NotificationSoundsResult> {
  return soundsCall(() => commands.setNotificationSoundsEvent(alert, on))
}

/** Replaces one alert's sound with a bundled tone. */
export function setNotificationSoundsTone(
  alert: NotificationAlert,
  tone: NotificationBuiltInTone,
): Promise<NotificationSoundsResult> {
  return soundsCall(() => commands.setNotificationSoundsTone(alert, tone))
}

/** Asks the native dialog for a WAV sound file and assigns it to `alert`. */
export function chooseNotificationSound(
  alert: NotificationAlert,
  title: string,
): Promise<NotificationSoundsResult> {
  return soundsCall(() => commands.chooseNotificationSound(alert, title))
}

/** Plays one alert's configured sound under the policy gates and reports how it went. */
export async function testNotificationSound(alert: NotificationAlert): Promise<NotificationTestResult> {
  try {
    return { ok: true, result: await commands.testNotificationSound(alert) }
  } catch (error) {
    return { ok: false, reason: reasonOf(error) }
  }
}

/** Plays a real alert's configured sound natively; silence on any refusal. */
export async function playNotificationSound(alert: NotificationAlert): Promise<void> {
  try {
    await commands.playNotificationSound(alert)
  } catch {
    // A notification sound is a courtesy, never an error over the user's work.
  }
}

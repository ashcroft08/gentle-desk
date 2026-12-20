// The alert's sound (notifications S2; notification-sounds T3): the sound the
// user configured in Gentle Shell's shared notifications.json, played natively
// by Rust (SoundPlayer on Windows, afplay/paplay elsewhere), so it matches the
// Gentle Shell / GPUI app and actually sounds in the webview. WebAudio is gone
// on purpose: it stayed suspended without a user gesture and ignored the shared
// policy. Nothing here throws; a refusal is silence.
import type { AlertKind } from './detect'
import { playNotificationSound } from './policy-bridge'

/** Plays the sound configured for `kind` in notifications.json, if it is due. */
export async function playTone(kind: AlertKind = 'reply'): Promise<void> {
  try {
    await playNotificationSound(kind)
  } catch {
    // silence, as the header says.
  }
}

// The alert's tone (notifications S2; notification-sounds T3): the sound the
// user configured in Gentle Shell's notifications.json, asked from the native
// player per alert kind, and silence when the bridge refuses.
import { afterEach, describe, expect, it, vi } from 'vitest'

const { playNotificationSound } = vi.hoisted(() => ({
  playNotificationSound: vi.fn<(alert: string) => Promise<void>>(async () => {}),
}))

vi.mock('./policy-bridge', () => ({ playNotificationSound }))

import { playTone } from './tone'

afterEach(() => {
  playNotificationSound.mockReset()
  playNotificationSound.mockResolvedValue(undefined)
})

describe('the alert tone', () => {
  it('asks the native player for the configured sound of the alert kind', async () => {
    await playTone('reply')
    await playTone('needs-you')
    await playTone('failure')

    expect(playNotificationSound.mock.calls.map((call) => call[0])).toEqual([
      'reply',
      'needs-you',
      'failure',
    ])
  })

  it('defaults to the reply sound when no kind is named', async () => {
    await playTone()
    expect(playNotificationSound).toHaveBeenCalledWith('reply')
  })

  it('resolves quietly when the native player cannot be reached', async () => {
    playNotificationSound.mockRejectedValueOnce(new Error('no shell'))
    await expect(playTone('reply')).resolves.toBeUndefined()
  })
})

// The push sheet's state and actions (web-push S3, T5; T9). The bell and the
// sheet share one instance, so the bell's label and green dot stay honest while
// the sheet is closed and after every action.
import {
  currentPermission,
  isInstalled,
  isPushSupported,
  readSubscription,
  subscribePush,
  unsubscribePush,
  type PushFailure,
  type PushPermission,
} from './push'

export type PushView = 'loading' | 'install' | 'offer' | 'active' | 'denied'

export function createPushState() {
  let view = $state<PushView>('loading')
  let busy = $state(false)
  let failure = $state<PushFailure | null>(null)
  let permission = $state<PushPermission>('default')

  function viewOf(next: PushPermission, subscribed: boolean): PushView {
    if (next === 'denied') return 'denied'
    if (next === 'granted' && subscribed) return 'active'
    return 'offer'
  }

  async function refresh(): Promise<void> {
    if (!isPushSupported() || !(await isInstalled())) {
      view = 'install'
      return
    }
    permission = currentPermission()
    const subscribed = (await readSubscription()) !== null
    view = viewOf(permission, subscribed)
  }

  async function activate(): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const result = await subscribePush()
    busy = false
    if (result.ok) {
      permission = 'granted'
      view = 'active'
      return
    }
    if (result.failure === 'permission-denied') {
      permission = 'denied'
      view = 'denied'
      return
    }
    failure = result.failure
  }

  /** The denied state's one action: ask the permission again, then try if it moved. */
  async function retry(): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    let asked: PushPermission = currentPermission()
    try {
      if (typeof Notification !== 'undefined' && typeof Notification.requestPermission === 'function') {
        asked = await Notification.requestPermission()
      }
    } catch {
      asked = 'denied'
    }
    permission = asked
    busy = false
    if (asked === 'denied') {
      view = 'denied'
      return
    }
    if (asked === 'granted') {
      await activate()
      return
    }
    view = 'offer'
  }

  async function deactivate(): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const result = await unsubscribePush()
    busy = false
    const next = currentPermission()
    permission = next
    view = next === 'denied' ? 'denied' : 'offer'
    if (!result.ok && result.failure !== 'permission-denied') {
      failure = result.failure
    }
  }

  return {
    get view() {
      return view
    },
    get busy() {
      return busy
    },
    get failure() {
      return failure
    },
    get active() {
      return view === 'active'
    },
    refresh,
    activate,
    retry,
    deactivate,
  }
}

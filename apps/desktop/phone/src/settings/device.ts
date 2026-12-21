// The phone's push device key and wording (pwa-parity S11, T13b): the id is the
// same `<label>|<created_at>` the desktop removal uses (truncated to whole epoch
// milliseconds), and every line is built from the safe device view fields only.
import type { PhonePushDeviceView_Serialize as Device } from '../../../src/phone/contract'
import type { SettingsCopy } from './copy'

/** The canonical device id, or `null` when the view names no usable time. */
export function pushDeviceId(device: Pick<Device, 'label' | 'created_at'>): string | null {
  const at = device.created_at
  if (at === null || !Number.isFinite(at) || at < 0) return null
  return `${device.label}|${Math.trunc(at)}`
}

function whenText(ms: number, language: 'en' | 'es'): string {
  const tag = language === 'es' ? 'es' : 'en'
  return new Intl.DateTimeFormat(tag, {
    day: 'numeric',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  }).format(new Date(ms))
}

function resultText(device: Device, copy: SettingsCopy): string {
  const result = device.last_result
  if (result === null || result === undefined) return ''
  const outcome = copy.phone.outcomes[result.outcome]
  if (result.outcome === 'network') {
    const network = result.network ?? 'other'
    return `${outcome} (${copy.phone.networks[network]})`
  }
  if (result.status !== null && result.status !== undefined) {
    return `${outcome} (HTTP ${result.status})`
  }
  return outcome
}

/** The device's created / last-push / last-result lines from the view alone. */
export function deviceLines(device: Device, copy: SettingsCopy, language: 'en' | 'es'): string[] {
  const lines: string[] = []
  if (device.created_at !== null) {
    lines.push(copy.phone.created(whenText(device.created_at, language)))
  }
  if (device.last_result !== null && device.last_result !== undefined) {
    const at = device.last_result.at_ms
    lines.push(copy.phone.lastResult(resultText(device, copy), at === null ? '' : whenText(at, language)))
  } else if (device.last_push_at !== null && device.last_push_at !== undefined) {
    lines.push(copy.phone.lastPush(whenText(device.last_push_at, language)))
  } else {
    lines.push(copy.phone.noPushYet)
  }
  return lines
}

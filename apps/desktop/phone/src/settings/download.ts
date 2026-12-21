// The safe settings export download (pwa-parity S11, T13b): a Blob and an anchor
// named `gentle-desk-settings.json`, using the document the server answered.
export const SETTINGS_FILENAME = 'gentle-desk-settings.json'

export function downloadSettings(doc: Record<string, unknown>): void {
  const blob = new Blob([JSON.stringify(doc, null, 2)], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  const anchor = document.createElement('a')
  anchor.href = url
  anchor.download = SETTINGS_FILENAME
  document.body.appendChild(anchor)
  anchor.click()
  anchor.remove()
  if (typeof URL.revokeObjectURL === 'function') URL.revokeObjectURL(url)
}

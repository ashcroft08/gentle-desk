// Landing on a control a Settings search picked (settings-improvements S2): the
// section is already open when this runs, so it scrolls the control into view,
// focuses it and lights it for a moment. One module-level timer keeps two quick
// picks from leaving two highlights behind.
let timer: ReturnType<typeof setTimeout> | null = null

export function focusSettingControl(targetId: string): void {
  const element = document.getElementById(targetId)
  if (element === null) return
  if (element instanceof HTMLElement) {
    element.scrollIntoView?.({ block: 'center' })
    element.focus({ preventScroll: true })
  }
  element.classList.add('settings-found')
  if (timer !== null) clearTimeout(timer)
  timer = setTimeout(() => {
    element.classList.remove('settings-found')
    timer = null
  }, 1400)
}

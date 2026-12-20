// The shell's global keyboard shortcuts (settings-improvements S2 extraction):
// Ctrl/Cmd+, opens Settings from anywhere, and Ctrl+Shift+A opens the Agents
// modal while a chat is open. Both ignore an IME composition and a key another
// handler already claimed, and neither steals a modified key it does not name.

/** Ctrl/Cmd+, opens Settings. The answer is the unsubscribe. */
export function watchSettingsShortcut(open: () => void): () => void {
  const onKey = (event: KeyboardEvent): void => {
    if (event.isComposing || event.defaultPrevented) return
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return
    if (event.key !== ',') return
    event.preventDefault()
    if (event.repeat) return
    open()
  }
  window.addEventListener('keydown', onKey)
  return () => window.removeEventListener('keydown', onKey)
}

/** Ctrl+Shift+A opens Agents. The answer is the unsubscribe. */
export function watchAgentsShortcut(open: () => void): () => void {
  const onKey = (event: KeyboardEvent): void => {
    if (!event.ctrlKey || !event.shiftKey || event.altKey || event.metaKey) return
    if (event.key.toLowerCase() !== 'a') return
    event.preventDefault()
    open()
  }
  window.addEventListener('keydown', onKey)
  return () => window.removeEventListener('keydown', onKey)
}

// The file drawer's find-bar state and keyboard rules (file-drawer-tabs T2):
// Ctrl/Cmd+F opens it only while the drawer is mounted, Escape closes it first,
// and the active match cycles through all matches of the current buffer.
import { cycleMatch, findMatches } from './file-find'
import type { FileFindState } from './file-cache'

export function createFileFind(text: () => string, afterClose: () => void) {
  let open = $state(false)
  let query = $state('')
  let index = $state(0)
  const matches = $derived(query === '' ? [] : findMatches(text(), query))
  const active = $derived(
    matches.length === 0 ? -1 : Math.min(Math.max(index, 0), matches.length - 1),
  )

  $effect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return
      if (event.key.toLowerCase() !== 'f') return
      event.preventDefault()
      open = true
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  })

  $effect(() => {
    if (!open) return
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return
      if (document.querySelector('[role="dialog"], [role="alertdialog"]') !== null) return
      event.preventDefault()
      event.stopPropagation()
      close()
    }
    window.addEventListener('keydown', onKey, true)
    return () => window.removeEventListener('keydown', onKey, true)
  })

  function setQuery(value: string): void {
    query = value
    index = 0
  }

  function next(): void {
    if (matches.length === 0) return
    index = cycleMatch(active, matches.length, 1)
  }

  function prev(): void {
    if (matches.length === 0) return
    index = cycleMatch(active, matches.length, -1)
  }

  function reset(): void {
    open = false
    query = ''
    index = 0
  }

  function close(): void {
    reset()
    afterClose()
  }

  function snapshot(): FileFindState {
    return { open, query, index }
  }

  function restore(next: FileFindState): void {
    open = next.open
    query = next.query
    index = next.index
  }

  return {
    get open() {
      return open
    },
    get query() {
      return query
    },
    get matches() {
      return matches
    },
    get active() {
      return active
    },
    setQuery,
    next,
    prev,
    reset,
    close,
    snapshot,
    restore,
  }
}

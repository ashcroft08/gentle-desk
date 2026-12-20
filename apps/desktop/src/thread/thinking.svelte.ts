// Whether the chat transcript draws its reasoning ("thinking") rows
// (shell-rail-pickers-modal S1): the effort picker's "Pensamiento en el chat"
// toggle. A display-only preference kept in localStorage (no Rust contract
// field), defaulting to visible; every failure reading or writing storage keeps
// the current value instead of throwing.

const KEY = 'gentle-desk:thinking-visible'

function read(): boolean {
  try {
    return globalThis.localStorage?.getItem(KEY) !== '0'
  } catch {
    return true
  }
}

let visible = $state<boolean>(read())

export const thinkingVisible = {
  get current(): boolean {
    return visible
  },
  set(next: boolean): void {
    visible = next
    try {
      globalThis.localStorage?.setItem(KEY, next ? '1' : '0')
    } catch {
      // In-memory preference still holds for this run.
    }
  },
}

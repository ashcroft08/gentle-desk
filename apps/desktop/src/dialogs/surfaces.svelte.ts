// The open state of the two view modals and the focus returns that close them
// (modals-views T1, S1-S2): each surface toggles independently of the chat, and
// closing one (its button, its close control or Escape) focuses the header button
// that opened it.
import { tick } from 'svelte'

/** One shell's two view-modal states and their toggles. */
export function createViewSurfaces() {
  const state = $state({ usageOpen: false, profileOpen: false })

  /** Leaves focus on the header button when the modal is closed. */
  function focus(name: 'usage' | 'profile'): void {
    void tick().then(() => {
      document.querySelector<HTMLElement>(`[data-view-toggle="${name}"]`)?.focus()
    })
  }

  /** Opens or closes one modal, returning focus on close. */
  function toggle(name: 'usage' | 'profile'): void {
    if (name === 'usage') {
      state.usageOpen = !state.usageOpen
      if (!state.usageOpen) focus('usage')
      return
    }
    state.profileOpen = !state.profileOpen
    if (!state.profileOpen) focus('profile')
  }

  /** Closes one modal after its own dialog asked to close (Escape/close control). */
  function close(name: 'usage' | 'profile'): void {
    if (name === 'usage') state.usageOpen = false
    else state.profileOpen = false
    focus(name)
  }

  return {
    state,
    toggleUsage: () => toggle('usage'),
    toggleProfile: () => toggle('profile'),
    closeUsage: () => close('usage'),
    closeProfile: () => close('profile'),
  }
}

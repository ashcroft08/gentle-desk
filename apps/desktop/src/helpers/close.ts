// The three ways back from an agent's thread (status-panel S12): the pressed card
// in the panel, Escape, and hiding the panel. The card's own toggle is the panel's
// (`panel/AgentsTab.svelte`); the two rules the SHELL answers live here, so the
// shell's file stays the layout it is and both rules are testable on their own.
//
// The escaping rule is the header's Perfil guard, word for word (S11): an open
// dialog owns Escape, and so does a text field - a caret keeps what it was typing.

import type { PanelAgentClockView_Serialize as AgentClock } from '../contract/bindings'

/**
 * Whether this key event is the thread's Escape (S12): Escape itself, with no
 * dialog above the thread and no text field holding the keyboard.
 */
export function closesThread(event: KeyboardEvent): boolean {
  if (event.key !== 'Escape') return false
  // A layer that already claimed Escape (a bits-ui modal, a nested dialog) owns it.
  if (event.defaultPrevented) return false
  // A dialog is the topmost layer: it closes, and the thread stays under it.
  if (document.querySelector('[role="dialog"], [role="alertdialog"]') !== null) return false
  const target = event.target
  if (
    target instanceof HTMLElement &&
    target.closest('input, textarea, [contenteditable="true"]') !== null
  ) {
    return false
  }
  return true
}

/**
 * Leaves the focus on the card of the agent whose thread just closed: the control
 * the reader used, and the one that opens it again. No card on screen (a panel
 * already hidden, a card that left the list) leaves the focus where it is.
 */
export function focusAgentCard(id: string): void {
  const card = Array.from(document.querySelectorAll<HTMLElement>('[data-agent-id]')).find(
    (element) => element.dataset.agentId === id && element.closest('[hidden]') === null,
  )
  if (card !== undefined) {
    card.focus()
    return
  }
  // No card on screen (the panel is folded): the header's panel toggle is the
  // control that brings the agents back.
  document.querySelector<HTMLElement>('[data-rail="agents"]')?.focus()
}

/**
 * The child's own start of the agent whose thread is open (S12): the value the
 * panel's card counts from, so both draw one number. `null` - no start, no
 * duration invented - for a thread the child gave no clock.
 */
export function startedAtOf(
  id: string | null,
  clocks: readonly AgentClock[] | null,
): number | null {
  if (id === null) return null
  return (clocks ?? []).find((clock) => clock.id === id)?.started_at ?? null
}

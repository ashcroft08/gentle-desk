// The conversation screen's six tabs (phone-redesign T3, S1; pwa-parity S9,
// S10, S11): Chat | Tareas | Agentes | Panel | Archivos | Perfil. The order and
// the keyboard walk are one rule, so the tablist and the route parser cannot
// disagree about which views exist.

/** The six views of one chat, in the tablist's order. */
export const CHAT_VIEWS = ['chat', 'tasks', 'agents', 'panel', 'files', 'profile'] as const

/** One of the conversation screen's tabs. */
export type ChatView = (typeof CHAT_VIEWS)[number]

/**
 * The view a keyboard key moves to from `current`: ArrowRight and ArrowLeft walk
 * the six tabs in a ring, Home and End jump to the ends, and every other key
 * asks for nothing (`null`).
 */
export function nextView(current: ChatView, key: string): ChatView | null {
  if (key === 'Home') return CHAT_VIEWS[0]
  if (key === 'End') return CHAT_VIEWS[CHAT_VIEWS.length - 1]
  const step = key === 'ArrowRight' ? 1 : key === 'ArrowLeft' ? -1 : 0
  if (step === 0) return null
  const index = CHAT_VIEWS.indexOf(current)
  return CHAT_VIEWS[(index + step + CHAT_VIEWS.length) % CHAT_VIEWS.length]
}

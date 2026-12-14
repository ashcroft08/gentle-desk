// The phone's four screens, as one hash route (phone-access S5).
//
// A HASH route and not a history one, for three reasons that belong to this
// build: the shell is one document served under a secret prefix that may change,
// the browser sees only the tailnet's root (Serve adds the prefix), and a deep
// link must survive a reload with no server rule to rewrite anything.
// `#/chat/<id>` is the same document at every depth, so the server (and the
// worker) never see a path it does not serve.
//
// The screens are the artboard's: the inbox (A), a chat's thread (B), that chat's
// agents (C) and one agent's thread (D). The arrow goes up ONE level, which is
// `parentOf`: an agent's thread to its chat's agents, agents to the chat, and a
// chat to the inbox.

/** Where the phone is right now. */
export type Route =
  | { kind: 'inbox' }
  | { kind: 'chat'; chat: string; view: 'chat' | 'agents' }
  | { kind: 'agent'; chat: string; agent: string }

/** The inbox, which is where a page with no route at all starts. */
export const INBOX: Route = { kind: 'inbox' }

/** The route a hash names. Anything this build does not know is the inbox. */
export function parseRoute(hash: string): Route {
  // An address is either empty (`about:blank#` never was one) or one of this
  // build's own hashes: anything else is not a screen.
  if (hash !== '' && !hash.startsWith('#')) return INBOX
  const path = hash.replace(/^#/, '')
  const parts = path.split('/').filter((part) => part !== '').map(decode)
  if (parts[0] !== 'chat' || parts[1] === undefined) return INBOX
  const chat = parts[1]
  if (parts[2] !== 'agents') return { kind: 'chat', chat, view: 'chat' }
  const agent = parts[3]
  if (agent === undefined) return { kind: 'chat', chat, view: 'agents' }
  return { kind: 'agent', chat, agent }
}

/** The hash that names `route`, ready for `location.hash`. */
export function routeHash(route: Route): string {
  switch (route.kind) {
    case 'inbox':
      return '#/'
    case 'chat':
      return route.view === 'agents'
        ? `#/chat/${encode(route.chat)}/agents`
        : `#/chat/${encode(route.chat)}`
    case 'agent':
      return `#/chat/${encode(route.chat)}/agents/${encode(route.agent)}`
  }
}

/**
 * The screen one level UP: the arrow's whole rule. An agent's thread goes back to
 * the agents of its chat, the agents back to that chat, and the inbox is the top -
 * it has no arrow at all.
 */
export function parentOf(route: Route): Route {
  switch (route.kind) {
    case 'inbox':
      return INBOX
    case 'chat':
      return route.view === 'agents' ? { kind: 'chat', chat: route.chat, view: 'chat' } : INBOX
    case 'agent':
      return { kind: 'chat', chat: route.chat, view: 'agents' }
  }
}

/** Whether two routes name the same screen (so a re-render opens no new stream). */
export function sameRoute(one: Route, other: Route): boolean {
  return routeHash(one) === routeHash(other)
}

/** One segment of a route: a chat id is a path, so it is escaped on the way out. */
function encode(segment: string): string {
  return encodeURIComponent(segment)
}

/** The inverse of [`encode`]: a hash this build cannot read is the inbox. */
function decode(segment: string): string {
  try {
    return decodeURIComponent(segment)
  } catch {
    return segment
  }
}

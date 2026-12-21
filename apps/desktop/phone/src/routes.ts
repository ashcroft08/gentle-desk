// The phone's screens and chat views, as one hash route (phone-access S5).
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

/**
 * Where the phone is right now.
 *
 * The four screens of 0.9.4 (the inbox, a chat's thread, its agents, one agent's
 * thread) plus, since phone-sessions S1, the history on a screen of its own and
 * one stored session read from it - both one level under the inbox.
 */
import type { ChatView } from './views'

export type Route =
  | { kind: 'inbox' }
  | { kind: 'history' }
  | { kind: 'saved'; session: string }
  | { kind: 'chat'; chat: string; view: ChatView }
  | { kind: 'agent'; chat: string; agent: string }
  | { kind: 'settings' }

/** The inbox, which is where a page with no route at all starts. */
export const INBOX: Route = { kind: 'inbox' }

/** The history, one level under the inbox. */
export const HISTORY: Route = { kind: 'history' }

/** The safe settings screen (pwa-parity S11, T13b), one level under the inbox. */
export const SETTINGS: Route = { kind: 'settings' }

/** The route a hash names. Anything this build does not know is the inbox. */
export function parseRoute(hash: string): Route {
  // An address is either empty (`about:blank#` never was one) or one of this
  // build's own hashes: anything else is not a screen.
  if (hash !== '' && !hash.startsWith('#')) return INBOX
  const path = hash.replace(/^#/, '')
  const parts = path.split('/').filter((part) => part !== '').map(decode)
  // The history (phone-sessions S1): `#/history`, and one of its sessions as
  // `#/history/<opaque id>` - the id is opaque and never a path (S3).
  if (parts[0] === 'history') {
    const session = parts[1]
    return session === undefined ? HISTORY : { kind: 'saved', session }
  }
  if (parts[0] === 'settings' && parts[1] === undefined) return SETTINGS
  if (parts[0] !== 'chat' || parts[1] === undefined) return INBOX
  const chat = parts[1]
  if (parts[2] === 'tasks') return { kind: 'chat', chat, view: 'tasks' }
  if (parts[2] === 'panel') return { kind: 'chat', chat, view: 'panel' }
  if (parts[2] === 'files') return { kind: 'chat', chat, view: 'files' }
  if (parts[2] === 'profile') return { kind: 'chat', chat, view: 'profile' }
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
    case 'history':
      return '#/history'
    case 'saved':
      return `#/history/${encode(route.session)}`
    case 'settings':
      return '#/settings'
    case 'chat':
      return route.view === 'chat'
        ? `#/chat/${encode(route.chat)}`
        : `#/chat/${encode(route.chat)}/${route.view}`
    case 'agent':
      return `#/chat/${encode(route.chat)}/agents/${encode(route.agent)}`
  }
}

/**
 * The screen one level UP: the arrow's whole rule. An agent's thread goes back to
 * the agents of its chat, the agents back to that chat, a stored session back to
 * the history, and the inbox is the top - it has no arrow at all.
 */
export function parentOf(route: Route): Route {
  switch (route.kind) {
    case 'inbox':
      return INBOX
    case 'history':
      return INBOX
    case 'saved':
      return HISTORY
    case 'settings':
      return INBOX
    case 'chat':
      return route.view === 'agents' ? { kind: 'chat', chat: route.chat, view: 'chat' } : INBOX
    case 'agent':
      return { kind: 'chat', chat: route.chat, view: 'agents' }
  }
}

/**
 * Whether the screen `route` names is drawn from a live STREAM (`live.ts`).
 *
 * The three of 0.9.4 are; the history and one stored session are one-shot GETs
 * answered in a piece (`read.ts`, phone-sessions S1, S2), because neither of them
 * changes while it is looked at - the app's saved sessions only move when the
 * user acts on the computer, and a stored file is read once.
 */
export function isStream(route: Route): boolean {
  return route.kind === 'inbox' || route.kind === 'chat' || route.kind === 'agent'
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

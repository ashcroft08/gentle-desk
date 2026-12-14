// The phone's three endpoints, as RELATIVE URLs (phone-access S5).
//
// Never absolute and never prefixed by hand: the page is served under a secret
// prefix (`/<64 hex>/`) that the user can rotate, and the build cannot know it.
// A relative URL is resolved by the browser against the address the phone opened,
// which is exactly the prefix - so this module names `api/inbox` and not
// `/0123.../api/inbox`.
//
// The three shapes are T2's routes: the whole inbox, one chat, one agent's
// thread. Every one of them is an event stream whose first event is a full
// snapshot (S4), so the client never asks for anything twice.

import type { Route } from './routes'

/** The inbox's own stream: every chat the app has open. */
export const INBOX_URL = 'api/inbox'

/** One chat's stream, by the id the inbox carried. */
export function chatUrl(chat: string): string {
  return `api/chat?id=${encodeURIComponent(chat)}`
}

/** One agent's thread, by its chat's id and its own. */
export function agentUrl(chat: string, agent: string): string {
  return `api/agent?chat=${encodeURIComponent(chat)}&agent=${encodeURIComponent(agent)}`
}

/** The one stream the screen `route` names. */
export function urlOf(route: Route): string {
  switch (route.kind) {
    case 'inbox':
      return INBOX_URL
    case 'chat':
      return chatUrl(route.chat)
    case 'agent':
      return agentUrl(route.chat, route.agent)
  }
}

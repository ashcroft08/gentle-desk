// The phone's three endpoints, as RELATIVE URLs (phone-access S5).
//
// Never absolute and never prefixed by hand: the page is served under a secret
// prefix (`/<64 hex>/`) that the user can rotate, and the build cannot know it.
// The browser opens the tailnet's ROOT (`https://<machine>/`), Tailscale adds the
// secret path itself, and a relative URL is resolved against that root - so this
// module names `api/inbox` and not `/0123.../api/inbox`.
//
// The three shapes are T2's routes: the whole inbox, one chat, one agent's
// thread. Every one of them is an event stream whose first event is a full
// snapshot (S4), so the client never asks for anything twice. The three ACTIONS
// of phase 2 (S6 P2) are the other half: `POST` routes with a JSON body, named
// here for the same reason - relative, and resolved against the root the phone
// was opened at.

import type { Route } from './routes'

/** The inbox's own stream: every chat the app has open. */
export const INBOX_URL = 'api/inbox'

/** The closed allowlist of what the phone may change (S6 P2): send, stop, answer, and
 *  - since phone-sessions S4 - continue (open a stored session as a chat). */
export const SEND_URL = 'api/send'
export const STOP_URL = 'api/stop'
export const ANSWER_URL = 'api/answer'
export const CONTINUE_URL = 'api/continue'
/** One D2 diagram drawn on the computer (pwa-parity S12, T14): the source and
 *  the current appearance; the computer runs its installed D2 CLI. */
export const DIAGRAM_URL = 'api/diagram'

/** New chat and close chat (phone-new-chat S1, S5, T3): the known workspaces
 *  read, the action that starts a chat in one of them, and the one that closes a
 *  chat. Relative like every other URL of this build. */
export const WORKSPACES_URL = 'api/workspaces'
export const NEW_URL = 'api/new'
export const CLOSE_URL = 'api/close'

/** The phone's stop of one agent (pwa-parity S1): the chat and the running
 *  agent's id, in one POST to the closed allowlist. */
export const AGENT_STOP_URL = 'api/agent/stop'

/** The new-chat sheet's workspace creation (pwa-parity S5): the desktop's
 *  "Create a new folder" for the phone, under a known workspace or the home
 *  folder. */
export const WORKSPACE_CREATE_URL = 'api/workspace/create'

/** The chat options sheet's two writes (pwa-parity S2): the desktop sidebar's own
 *  rename and delete, for the open chat the sheet names. */
export const CHAT_RENAME_URL = 'api/chat/rename'
export const CHAT_DELETE_URL = 'api/chat/delete'

/** The files browser and folder picker of the phone (pwa-parity S10): one
 *  workspace's relative file list, one read-only file, the child folders of a
 *  base folder, and the write that adopts an existing folder as a workspace. */
export const TREE_URL = 'api/tree'
export const FILE_URL = 'api/file'
export const FOLDERS_URL = 'api/folders'
export const WORKSPACE_ADOPT_URL = 'api/workspace/adopt'

/** One workspace's code search (pwa-parity S10, T11): the opaque workspace id
 *  and the literal query, answered without any absolute path. */
export const SEARCH_URL = 'api/search'

/** The composer's options (pwa-parity S6): the app's catalog for a NEW chat
 *  (one GET), and the three writes of an OPEN chat - ask its child for its
 *  options, make a model its model, set its thinking level. */
export const COMPOSER_URL = 'api/composer'
export const CHAT_COMPOSER_URL = 'api/chat/composer'
export const CHAT_MODEL_URL = 'api/chat/model'
export const CHAT_EFFORT_URL = 'api/chat/effort'

/** The queued prompts of an open chat (pwa-parity S7): take one out to edit it
 *  (its text is answered) or drop it. */
export const QUEUE_TAKE_URL = 'api/queue/take'
export const QUEUE_DROP_URL = 'api/queue/drop'

/** The panel's review-mode switch (pwa-parity S9): the two writes of the
 *  Revisión tab, both answering `{"ok":true}` while the child's own answer
 *  arrives in the next chat snapshot. */
export const REVIEW_MODE_URL = 'api/review/mode'
export const REVIEW_CONFIRM_URL = 'api/review/confirm'

/** Phone attachments (phone-attachments S3-S5, T4): the upload route with its
 *  larger body bound, and the remove route that takes one pending item back off. */
export const UPLOAD_URL = 'api/upload'
export const UPLOAD_REMOVE_URL = 'api/upload/remove'

/** The history's list (phone-sessions S1, S8): one GET, filtered by workspace. */
export const SAVED_URL = 'api/saved'

/** Web Push (web-push S3, T5): the key read and the two subscription writes. */
export const PUSH_KEY_URL = 'api/push/key'
export const PUSH_SUBSCRIBE_URL = 'api/push/subscribe'
export const PUSH_UNSUBSCRIBE_URL = 'api/push/unsubscribe'

/** The safe settings screen (pwa-parity S11, T13b): the view and safe document
 *  reads, the import action and the closed set of preference/push writes. */
export const SETTINGS_URL = 'api/settings'
export const SETTINGS_EXPORT_URL = 'api/settings/export'
export const SETTINGS_IMPORT_URL = 'api/settings/import'
export const SETTINGS_THEME_URL = 'api/settings/theme'
export const SETTINGS_FONT_URL = 'api/settings/font'
export const SETTINGS_LANGUAGE_URL = 'api/settings/language'
export const SETTINGS_NOTIFICATIONS_URL = 'api/settings/notifications'
export const SETTINGS_TERMINAL_URL = 'api/settings/terminal'
export const SETTINGS_TERMINAL_RESET_URL = 'api/settings/terminal/reset'
export const SETTINGS_EDITOR_URL = 'api/settings/editor'
export const SETTINGS_EDITOR_RESET_URL = 'api/settings/editor/reset'
export const SETTINGS_PUSH_URL = 'api/settings/push'
export const SETTINGS_PUSH_REMOVE_URL = 'api/settings/push/remove'
export const SETTINGS_PUSH_TEST_URL = 'api/settings/push/test'

/** One chat's own per-chat profile (pwa-parity S11, T13c): the read ask, the
 *  apply (session or default mode) and the confirmation resend whose token stays
 *  Rust-side. */
export const PROFILE_REFRESH_URL = 'api/profile/refresh'
export const PROFILE_APPLY_URL = 'api/profile/apply'
export const PROFILE_CONFIRM_URL = 'api/profile/confirm'

/** One chat's stream, by the id the inbox carried. */
export function chatUrl(chat: string): string {
  return `api/chat?id=${encodeURIComponent(chat)}`
}

/** One agent's thread, by its chat's id and its own. */
export function agentUrl(chat: string, agent: string): string {
  return `api/agent?chat=${encodeURIComponent(chat)}&agent=${encodeURIComponent(agent)}`
}

/**
 * The saved list, for every workspace or for the one `workspace` names.
 *
 * The filter is the OPAQUE workspace id (S8) and never a path: the server filters
 * its own index by it and answers the real total FOR THAT FILTER. The optional
 * `offset` asks the next page of 50 (`pwa-parity S3`) and `query` is the search
 * text the server matches over every stored session - the two keep their order in
 * the query string so a test can name the exact URL.
 */
export function savedUrl(
  workspace: string | null,
  options: { offset?: number; query?: string } = {},
): string {
  const params: string[] = []
  if (workspace !== null) params.push(`workspace=${encodeURIComponent(workspace)}`)
  const offset = options.offset ?? 0
  if (offset > 0) params.push(`offset=${offset}`)
  const text = options.query?.trim() ?? ''
  if (text !== '') params.push(`q=${encodeURIComponent(text)}`)
  return params.length === 0 ? SAVED_URL : `${SAVED_URL}?${params.join('&')}`
}

/** One page of a stored session's READ-ONLY transcript (phone-sessions S2;
 *  pwa-parity S4), by its opaque id. `before` skips that many of the newest
 *  messages: 0 asks the newest page, `items already loaded` the earlier one. */
export function sessionUrl(session: string, before = 0): string {
  const base = `api/session?id=${encodeURIComponent(session)}`
  return before > 0 ? `${base}&before=${before}` : base
}

/** One known workspace's relative file listing (pwa-parity S10), by its opaque id. */
export function treeUrl(workspace: string): string {
  return `${TREE_URL}?workspace=${encodeURIComponent(workspace)}`
}

/** One read-only file inside a workspace (pwa-parity S10): the opaque id and the
 *  relative path, both escaped so a space or `#` in a name reaches the server whole. */
export function fileUrl(workspace: string, path: string): string {
  return `${FILE_URL}?workspace=${encodeURIComponent(workspace)}&path=${encodeURIComponent(path)}`
}

/** One workspace's code search (pwa-parity S10, T11): the opaque workspace id and
 *  the query in a fixed order, both escaped so a space, `#` or unicode reaches
 *  the server whole. */
export function searchUrl(workspace: string, query: string): string {
  return `${SEARCH_URL}?workspace=${encodeURIComponent(workspace)}&q=${encodeURIComponent(query)}`
}

/** The child folders of a base folder (pwa-parity S10): `workspace` omitted or
 *  null is the home folder, and an absent or empty `path` is the base itself.
 *  The order is fixed (workspace, then path) so a test can name the exact URL. */
export function foldersUrl(
  options: { workspace?: string | null; path?: string } = {},
): string {
  const params: string[] = []
  if (options.workspace !== undefined && options.workspace !== null && options.workspace !== '') {
    params.push(`workspace=${encodeURIComponent(options.workspace)}`)
  }
  const path = options.path ?? ''
  if (path !== '') params.push(`path=${encodeURIComponent(path)}`)
  return params.length === 0 ? FOLDERS_URL : `${FOLDERS_URL}?${params.join('&')}`
}

/** The one stream the screen `route` names. The history's two screens do not
 *  stream: they read once (`savedUrl`, `sessionUrl`, `read.ts`). */
export function urlOf(route: Route): string {
  switch (route.kind) {
    case 'inbox':
      return INBOX_URL
    case 'chat':
      return chatUrl(route.chat)
    case 'agent':
      return agentUrl(route.chat, route.agent)
    case 'history':
      return SAVED_URL
    case 'saved':
      return sessionUrl(route.session)
    case 'settings':
      return SETTINGS_URL
  }
}

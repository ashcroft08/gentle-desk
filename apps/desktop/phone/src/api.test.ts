// The phone's endpoints (phone-access S5): every one of them is RELATIVE to the
// address the page was opened at, because the server serves it under a secret
// prefix the build cannot know and the user can rotate.

import { describe, expect, it } from 'vitest'
import {
  AGENT_STOP_URL,
  agentUrl,
  ANSWER_URL,
  chatUrl,
  CHAT_DELETE_URL,
  CHAT_RENAME_URL,
  CLOSE_URL,
  CONTINUE_URL,
  DIAGRAM_URL,
  FILE_URL,
  fileUrl,
  FOLDERS_URL,
  foldersUrl,
  INBOX_URL,
  NEW_URL,
  PROFILE_APPLY_URL,
  PROFILE_CONFIRM_URL,
  PROFILE_REFRESH_URL,
  PUSH_KEY_URL,
  PUSH_SUBSCRIBE_URL,
  PUSH_UNSUBSCRIBE_URL,
  REVIEW_CONFIRM_URL,
  REVIEW_MODE_URL,
  SEARCH_URL,
  searchUrl,
  SEND_URL,
  SETTINGS_EDITOR_RESET_URL,
  SETTINGS_EDITOR_URL,
  SETTINGS_EXPORT_URL,
  SETTINGS_FONT_URL,
  SETTINGS_IMPORT_URL,
  SETTINGS_LANGUAGE_URL,
  SETTINGS_NOTIFICATIONS_URL,
  SETTINGS_PUSH_REMOVE_URL,
  SETTINGS_PUSH_TEST_URL,
  SETTINGS_PUSH_URL,
  SETTINGS_TERMINAL_RESET_URL,
  SETTINGS_TERMINAL_URL,
  SETTINGS_THEME_URL,
  SETTINGS_URL,
  STOP_URL,
  savedUrl,
  SAVED_URL,
  sessionUrl,
  TREE_URL,
  treeUrl,
  UPLOAD_REMOVE_URL,
  UPLOAD_URL,
  urlOf,
  WORKSPACE_ADOPT_URL,
  WORKSPACE_CREATE_URL,
  WORKSPACES_URL,
} from './api'

/** Every URL this module can produce. */
const ALL = [
  INBOX_URL,
  chatUrl('chat-one'),
  chatUrl('C:\\sessions\\a b#1.jsonl'),
  agentUrl('chat-one', 'h1'),
  agentUrl('C:\\sessions\\a b#1.jsonl', 'ag/ent'),
  savedUrl(null),
  savedUrl('4f2a9c1e5b7d8a3f'),
  sessionUrl('4f2a9c1e5b7d8a3f'),
  PUSH_KEY_URL,
  PUSH_SUBSCRIBE_URL,
  PUSH_UNSUBSCRIBE_URL,
  WORKSPACES_URL,
  WORKSPACE_CREATE_URL,
  WORKSPACE_ADOPT_URL,
  NEW_URL,
  CLOSE_URL,
  SEND_URL,
  STOP_URL,
  ANSWER_URL,
  CONTINUE_URL,
  DIAGRAM_URL,
  AGENT_STOP_URL,
  CHAT_RENAME_URL,
  CHAT_DELETE_URL,
  REVIEW_MODE_URL,
  REVIEW_CONFIRM_URL,
  UPLOAD_URL,
  UPLOAD_REMOVE_URL,
  TREE_URL,
  FILE_URL,
  FOLDERS_URL,
  SEARCH_URL,
  searchUrl('4f2a9c1e5b7d8a3f', 'a b#1'),
  treeUrl('4f2a9c1e5b7d8a3f'),
  fileUrl('4f2a9c1e5b7d8a3f', 'src/a b.ts'),
  foldersUrl(),
  foldersUrl({ workspace: '4f2a9c1e5b7d8a3f', path: 'a b' }),
  SETTINGS_URL,
  SETTINGS_EXPORT_URL,
  SETTINGS_IMPORT_URL,
  SETTINGS_THEME_URL,
  SETTINGS_FONT_URL,
  SETTINGS_LANGUAGE_URL,
  SETTINGS_NOTIFICATIONS_URL,
  SETTINGS_TERMINAL_URL,
  SETTINGS_TERMINAL_RESET_URL,
  SETTINGS_EDITOR_URL,
  SETTINGS_EDITOR_RESET_URL,
  SETTINGS_PUSH_URL,
  SETTINGS_PUSH_REMOVE_URL,
  SETTINGS_PUSH_TEST_URL,
  PROFILE_REFRESH_URL,
  PROFILE_APPLY_URL,
  PROFILE_CONFIRM_URL,
]

describe("the phone's endpoints", () => {
  it('never names an absolute address or a hard-coded prefix', () => {
    for (const url of ALL) {
      expect(url.startsWith('/')).toBe(false)
      expect(url).not.toMatch(/^https?:/i)
      expect(url).not.toMatch(/^\/\/ /)
      // A secret prefix is 64 hex characters: no URL here may carry one.
      expect(url).not.toMatch(/[0-9a-f]{64}/)
    }
  })

  it('escapes an id the way the server decodes it', () => {
    const url = chatUrl('C:\\sessions\\a b#1.jsonl')

    expect(url).toBe(
      `api/chat?id=${encodeURIComponent('C:\\sessions\\a b#1.jsonl')}`,
    )
    expect(url).not.toContain(' ')
    expect(url).not.toContain('#')
  })

  it('carries both ids an agent asks about', () => {
    expect(agentUrl('chat one', 'h/1')).toBe(
      `api/agent?chat=${encodeURIComponent('chat one')}&agent=${encodeURIComponent('h/1')}`,
    )
  })

  it('answers one stream per screen, and the inbox for the inbox', () => {
    expect(urlOf({ kind: 'inbox' })).toBe(INBOX_URL)
    expect(urlOf({ kind: 'chat', chat: 'c', view: 'chat' })).toBe(chatUrl('c'))
    expect(urlOf({ kind: 'chat', chat: 'c', view: 'tasks' })).toBe(chatUrl('c'))
    expect(urlOf({ kind: 'chat', chat: 'c', view: 'agents' })).toBe(chatUrl('c'))
    expect(urlOf({ kind: 'chat', chat: 'c', view: 'panel' })).toBe(chatUrl('c'))
    expect(urlOf({ kind: 'chat', chat: 'c', view: 'files' })).toBe(chatUrl('c'))
    expect(urlOf({ kind: 'chat', chat: 'c', view: 'profile' })).toBe(chatUrl('c'))
    expect(urlOf({ kind: 'agent', chat: 'c', agent: 'h1' })).toBe(agentUrl('c', 'h1'))
    expect(urlOf({ kind: 'settings' })).toBe(SETTINGS_URL)
  })

  // The history's two reads (phone-sessions S1, S2, S8): one GET each, and the
  // filter is the opaque workspace id, never a path.
  it('names the saved list, with and without the workspace filter', () => {
    expect(SAVED_URL).toBe('api/saved')
    expect(savedUrl(null)).toBe('api/saved')
    expect(savedUrl('id-a')).toBe('api/saved?workspace=id-a')
    expect(savedUrl('a b&c')).toBe(`api/saved?workspace=${encodeURIComponent('a b&c')}`)
  })

  it('names the next page and the search text in a fixed order (pwa-parity S3)', () => {
    expect(savedUrl(null, { offset: 50 })).toBe('api/saved?offset=50')
    expect(savedUrl(null, { query: '  wallpaper  ' })).toBe('api/saved?q=wallpaper')
    expect(savedUrl('id-a', { offset: 50, query: 'a b' })).toBe(
      `api/saved?workspace=id-a&offset=50&q=${encodeURIComponent('a b')}`,
    )
    expect(savedUrl(null, { offset: 0, query: '   ' })).toBe('api/saved')
  })

  it("names one stored session's transcript by its opaque id", () => {
    expect(sessionUrl('4f2a')).toBe('api/session?id=4f2a')
    expect(sessionUrl('4f2a', 0)).toBe('api/session?id=4f2a')
    expect(sessionUrl('4f2a', 50)).toBe('api/session?id=4f2a&before=50')
    expect(sessionUrl('a b#1')).toBe(`api/session?id=${encodeURIComponent('a b#1')}`)
    expect(sessionUrl('a b#1')).not.toContain('#')
  })

  // Web Push's three routes (web-push T5): the key read and the two writes.
  it('names the push key and the two subscription writes, relatively', () => {
    expect(PUSH_KEY_URL).toBe('api/push/key')
    expect(PUSH_SUBSCRIBE_URL).toBe('api/push/subscribe')
    expect(PUSH_UNSUBSCRIBE_URL).toBe('api/push/unsubscribe')
  })

  // The new-chat and close-chat routes (phone-new-chat S1, S5, T3).
  it('names workspaces, new and close, relatively', () => {
    expect(WORKSPACES_URL).toBe('api/workspaces')
    expect(NEW_URL).toBe('api/new')
    expect(CLOSE_URL).toBe('api/close')
  })

  // The panel's review-mode writes (pwa-parity S9): the switch and its confirm.
  it('names the review mode and review confirm routes, relatively', () => {
    expect(REVIEW_MODE_URL).toBe('api/review/mode')
    expect(REVIEW_CONFIRM_URL).toBe('api/review/confirm')
  })

  // Phone attachments (phone-attachments T4): the two upload routes.
  it('names upload and upload/remove, relatively', () => {
    expect(UPLOAD_URL).toBe('api/upload')
    expect(UPLOAD_REMOVE_URL).toBe('api/upload/remove')
  })

  // The files browser and folder picker (pwa-parity S10, T10).
  it('names the tree, file and folders reads with encoded queries', () => {
    expect(TREE_URL).toBe('api/tree')
    expect(treeUrl('4f2a')).toBe('api/tree?workspace=4f2a')
    expect(treeUrl('a b&c')).toBe(`api/tree?workspace=${encodeURIComponent('a b&c')}`)

    expect(FILE_URL).toBe('api/file')
    expect(fileUrl('w1', 'src/a b.ts')).toBe(
      `api/file?workspace=w1&path=${encodeURIComponent('src/a b.ts')}`,
    )
    expect(fileUrl('w1', 'a/b.md')).toBe('api/file?workspace=w1&path=a%2Fb.md')

    expect(FOLDERS_URL).toBe('api/folders')
    expect(foldersUrl()).toBe('api/folders')
    expect(foldersUrl({ workspace: 'w1' })).toBe('api/folders?workspace=w1')
    expect(foldersUrl({ path: 'a b' })).toBe(`api/folders?path=${encodeURIComponent('a b')}`)
    expect(foldersUrl({ workspace: 'w1', path: 'a/b' })).toBe(
      'api/folders?workspace=w1&path=a%2Fb',
    )
    expect(foldersUrl({ workspace: null, path: '' })).toBe('api/folders')
  })

  it('names the adopt workspace write, relatively', () => {
    expect(WORKSPACE_ADOPT_URL).toBe('api/workspace/adopt')
  })

  // Workspace code search (pwa-parity S10, T11): the opaque workspace id and
  // the query in a fixed order, both escaped.
  it('names the search read with encoded workspace and query in a fixed order', () => {
    expect(SEARCH_URL).toBe('api/search')
    expect(searchUrl('w1', 'alpha')).toBe('api/search?workspace=w1&q=alpha')
    expect(searchUrl('a b', 'x#1')).toBe(
      `api/search?workspace=${encodeURIComponent('a b')}&q=${encodeURIComponent('x#1')}`,
    )
    expect(searchUrl('w1', 'a b#ñ')).toBe(
      `api/search?workspace=w1&q=${encodeURIComponent('a b#ñ')}`,
    )
    expect(searchUrl('w1', 'a b#ñ')).not.toContain(' ')
    expect(searchUrl('w1', 'a b#ñ')).not.toContain('#')
  })

  it('names every safe settings route relatively (pwa-parity S11, T13b)', () => {
    expect(SETTINGS_URL).toBe('api/settings')
    expect(SETTINGS_EXPORT_URL).toBe('api/settings/export')
    expect(SETTINGS_IMPORT_URL).toBe('api/settings/import')
    expect(SETTINGS_THEME_URL).toBe('api/settings/theme')
    expect(SETTINGS_FONT_URL).toBe('api/settings/font')
    expect(SETTINGS_LANGUAGE_URL).toBe('api/settings/language')
    expect(SETTINGS_NOTIFICATIONS_URL).toBe('api/settings/notifications')
    expect(SETTINGS_TERMINAL_URL).toBe('api/settings/terminal')
    expect(SETTINGS_TERMINAL_RESET_URL).toBe('api/settings/terminal/reset')
    expect(SETTINGS_EDITOR_URL).toBe('api/settings/editor')
    expect(SETTINGS_EDITOR_RESET_URL).toBe('api/settings/editor/reset')
    expect(SETTINGS_PUSH_URL).toBe('api/settings/push')
    expect(SETTINGS_PUSH_REMOVE_URL).toBe('api/settings/push/remove')
    expect(SETTINGS_PUSH_TEST_URL).toBe('api/settings/push/test')
  })

  it('names the three per-chat profile routes relatively (pwa-parity S11, T13c)', () => {
    expect(PROFILE_REFRESH_URL).toBe('api/profile/refresh')
    expect(PROFILE_APPLY_URL).toBe('api/profile/apply')
    expect(PROFILE_CONFIRM_URL).toBe('api/profile/confirm')
  })

  it('names the diagram render route relatively (pwa-parity S12, T14)', () => {
    expect(DIAGRAM_URL).toBe('api/diagram')
  })
})

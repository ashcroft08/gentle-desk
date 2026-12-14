// The phone's endpoints (phone-access S5): every one of them is RELATIVE to the
// address the page was opened at, because the server serves it under a secret
// prefix the build cannot know and the user can rotate.

import { describe, expect, it } from 'vitest'
import { agentUrl, chatUrl, INBOX_URL, urlOf } from './api'

/** Every URL this module can produce. */
const ALL = [
  INBOX_URL,
  chatUrl('chat-one'),
  chatUrl('C:\\sessions\\a b#1.jsonl'),
  agentUrl('chat-one', 'h1'),
  agentUrl('C:\\sessions\\a b#1.jsonl', 'ag/ent'),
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
    expect(urlOf({ kind: 'chat', chat: 'c', view: 'agents' })).toBe(chatUrl('c'))
    expect(urlOf({ kind: 'agent', chat: 'c', agent: 'h1' })).toBe(agentUrl('c', 'h1'))
  })
})

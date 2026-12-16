// The header's one line while a chat is still opening (phone-chat-states T3/S6):
// when the snapshot has not arrived yet, the best known row names it - the
// history row when the chat was opened from there.

import { describe, expect, it } from 'vitest'
import { chat, detail, savedRow, savedView } from '../../src/test-support/phone'
import { phoneCopy } from './copy'
import { headOf } from './head'

const ES = phoneCopy('es')

describe('the chat header while loading', () => {
  it('keeps the history row title and context when the chat came from the history', () => {
    const row = savedRow('4f2a', { title: 'Fix the sidebar mark', workspace: 'gentle-desk' })
    const head = headOf(
      { kind: 'chat', chat: 'session:4f2a', view: 'chat' },
      {
        copy: ES,
        language: 'es',
        now: 0,
        label: null,
        inbox: null,
        chat: null,
        agent: null,
        saved: savedView([row]),
        thread: null,
      },
    )

    expect(head.title).toBe('Fix the sidebar mark')
    expect(head.context).toBe('gentle-desk \u00b7 última vez hace 3 d')
  })

  it('keeps the loaded chat title and context once the snapshot arrives', () => {
    const row = chat('chat-one', { title: 'Seguimos con gentle-desk', workspace: 'gentle-desk' })
    const head = headOf(
      { kind: 'chat', chat: row.id, view: 'chat' },
      {
        copy: ES,
        language: 'es',
        now: 0,
        label: null,
        inbox: null,
        chat: detail(row),
        agent: null,
        saved: null,
        thread: null,
      },
    )

    expect(head.title).toBe('Seguimos con gentle-desk')
    expect(head.context).toBe('gentle-desk \u00b7 Claude Sonnet 5.5')
  })
})

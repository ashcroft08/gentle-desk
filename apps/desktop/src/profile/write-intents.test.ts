// The profile writes as VALUES (profile-management L8, profiles-editor T4, T5):
// each names the profile the editor belongs to - never the one this chat uses -
// and the chat whose child writes it, and none of them applies anything. The
// failure rule too: a notice belongs to the profile the attempt named.
import { describe, expect, it } from 'vitest'
import { failedProfile, profileWrite } from './write-intents'

const STEPS = [{ model: 'openai/gpt-next', thinking: null }]

describe('the writes on one profile', () => {
  it('names the profile it was given, and the chat, in every one of them', () => {
    // `fast` is NOT the profile the chat uses: that is the whole point of L8.
    expect(
      profileWrite('chat-1', 'fast', {
        kind: 'agent',
        agent: 'worker',
        route: { model: 'openai/gpt-next', thinking: 'low' },
      }),
    ).toEqual({
      type: 'SaveChatProfileAgent',
      data: {
        chat_id: 'chat-1',
        profile: 'fast',
        agent: 'worker',
        model: 'openai/gpt-next',
        thinking: 'low',
      },
    })
    expect(profileWrite('chat-1', 'fast', { kind: 'chain', agent: '*', steps: STEPS })).toEqual({
      type: 'SaveChatProfileChain',
      data: { chat_id: 'chat-1', profile: 'fast', agent: '*', steps: STEPS },
    })
    expect(
      profileWrite('chat-1', 'fast', { kind: 'new-chain', key: 'worker', steps: STEPS }),
    ).toEqual({
      type: 'SaveChatProfileNewChain',
      data: { chat_id: 'chat-1', profile: 'fast', key: 'worker', steps: STEPS },
    })
  })

  it('carries a cleared cell as no value at all', () => {
    expect(
      profileWrite('chat-1', 'fast', {
        kind: 'agent',
        agent: 'worker',
        route: { model: null, thinking: null },
      }),
    ).toEqual({
      type: 'SaveChatProfileAgent',
      data: { chat_id: 'chat-1', profile: 'fast', agent: 'worker', model: null, thinking: null },
    })
  })
})

describe('the profile a failed write belongs to', () => {
  it('is the one the attempt named, per kind of write', () => {
    const attempt = { profile: 'fast', kind: 'chain' } as const

    expect(failedProfile(attempt, 'chain', true, 'team')).toBe('fast')
    // A notice of another kind is not that attempt's: the used profile's view.
    expect(failedProfile(attempt, 'agent', true, 'team')).toBe('team')
  })

  it('says nothing when nothing failed, and falls back to the used profile', () => {
    expect(failedProfile({ profile: 'fast', kind: 'agent' }, 'agent', false, 'team')).toBeNull()
    expect(failedProfile(null, 'new-chain', true, 'team')).toBe('team')
    expect(failedProfile(null, 'agent', true, null)).toBeNull()
  })
})

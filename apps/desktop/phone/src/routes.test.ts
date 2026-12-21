// The phone's four screens (phone-access S5): the hash route that names them, the
// arrow that goes up one level, and the deep link a reload has to survive.
//
// A route here is the whole of the navigation, so every case is a string in and a
// route out: `#/chat/<id>/agents/<agent>` is an agent's thread, and the parent of
// that is its chat's agents, then the chat, then the inbox.

import { describe, expect, it } from 'vitest'
import { INBOX, isStream, parentOf, parseRoute, routeHash, sameRoute, type Route } from './routes'

/** One chat id with the characters a path would otherwise eat. */
const ID = 'C:\\sessions\\a b#1.jsonl'

describe('the address of a screen', () => {
  it('reads the four screens the artboard draws', () => {
    expect(parseRoute('')).toEqual(INBOX)
    expect(parseRoute('#/')).toEqual(INBOX)
    expect(parseRoute('#/chat/chat-one')).toEqual({ kind: 'chat', chat: 'chat-one', view: 'chat' })
    expect(parseRoute('#/chat/chat-one/tasks')).toEqual({
      kind: 'chat',
      chat: 'chat-one',
      view: 'tasks',
    })
    expect(parseRoute('#/chat/chat-one/agents')).toEqual({
      kind: 'chat',
      chat: 'chat-one',
      view: 'agents',
    })
    expect(parseRoute('#/chat/chat-one/panel')).toEqual({
      kind: 'chat',
      chat: 'chat-one',
      view: 'panel',
    })
    expect(parseRoute('#/chat/chat-one/files')).toEqual({
      kind: 'chat',
      chat: 'chat-one',
      view: 'files',
    })
    expect(parseRoute('#/chat/chat-one/profile')).toEqual({
      kind: 'chat',
      chat: 'chat-one',
      view: 'profile',
    })
    expect(parseRoute('#/chat/chat-one/agents/h1')).toEqual({
      kind: 'agent',
      chat: 'chat-one',
      agent: 'h1',
    })
    expect(parseRoute('#/settings')).toEqual({ kind: 'settings' })
  })

  it('writes a route back as the address any reload can open', () => {
    for (const route of [
      INBOX,
      { kind: 'chat', chat: 'chat-one', view: 'chat' },
      { kind: 'chat', chat: 'chat-one', view: 'tasks' },
      { kind: 'chat', chat: 'chat-one', view: 'agents' },
      { kind: 'chat', chat: 'chat-one', view: 'panel' },
      { kind: 'chat', chat: 'chat-one', view: 'files' },
      { kind: 'chat', chat: 'chat-one', view: 'profile' },
      { kind: 'agent', chat: 'chat-one', agent: 'h1' },
      { kind: 'settings' },
    ] satisfies Route[]) {
      expect(parseRoute(routeHash(route))).toEqual(route)
    }
  })

  it('survives a chat id that a path would otherwise eat', () => {
    const route: Route = { kind: 'agent', chat: ID, agent: 'ag/ent' }

    const hash = routeHash(route)

    expect(hash).not.toContain(' ')
    expect(hash).not.toContain('#1')
    expect(parseRoute(hash)).toEqual(route)
  })

  it('falls back to the inbox for an address it cannot read', () => {
    for (const hash of ['#/nope', '#/chat', '#/chat/', '#/%E0%A4%A', 'chat/x']) {
      expect(parseRoute(hash)).toEqual(INBOX)
    }
  })
})

describe('the arrow', () => {
  it('goes up exactly one level, and the inbox is the top', () => {
    const agent: Route = { kind: 'agent', chat: 'c', agent: 'h1' }
    const agentsOfChat: Route = { kind: 'chat', chat: 'c', view: 'agents' }
    const chat: Route = { kind: 'chat', chat: 'c', view: 'chat' }

    expect(parentOf(agent)).toEqual(agentsOfChat)
    expect(parentOf(agentsOfChat)).toEqual(chat)
    expect(parentOf(chat)).toEqual(INBOX)
    expect(parentOf(INBOX)).toEqual(INBOX)
  })

  it('goes from the Tareas, Panel, Archivos and Perfil tabs straight back to the inbox', () => {
    expect(parentOf({ kind: 'chat', chat: 'c', view: 'tasks' })).toEqual(INBOX)
    expect(parentOf({ kind: 'chat', chat: 'c', view: 'panel' })).toEqual(INBOX)
    expect(parentOf({ kind: 'chat', chat: 'c', view: 'files' })).toEqual(INBOX)
    expect(parentOf({ kind: 'chat', chat: 'c', view: 'profile' })).toEqual(INBOX)
    expect(parentOf({ kind: 'settings' })).toEqual(INBOX)
  })

  it('knows two routes that name the same screen', () => {
    expect(sameRoute(INBOX, parseRoute('#'))).toBe(true)
    expect(sameRoute(INBOX, { kind: 'chat', chat: 'c', view: 'chat' })).toBe(false)
  })
})

// The history is on its own screen (phone-sessions S1, L7): one level under the
// inbox, and one stored session one level under that - so the arrow's rule is the
// same rule, and a deep link survives a reload like every other one.
describe('the history, and one stored session', () => {
  it('reads the history and a saved session from the address', () => {
    expect(parseRoute('#/history')).toEqual({ kind: 'history' })
    expect(parseRoute('#/history/4f2a9c1e')).toEqual({ kind: 'saved', session: '4f2a9c1e' })
  })

  it('writes them back as addresses a reload can open', () => {
    for (const route of [{ kind: 'history' }, { kind: 'saved', session: 'a/1 b' }] satisfies Route[]) {
      expect(parseRoute(routeHash(route))).toEqual(route)
    }
  })

  it('goes up one level: a stored session to the history, the history to the inbox', () => {
    expect(parentOf({ kind: 'saved', session: 'a1' })).toEqual({ kind: 'history' })
    expect(parentOf({ kind: 'history' })).toEqual(INBOX)
  })

  it('names exactly the three routes that stream, and the two that do not', () => {
    for (const route of [
      INBOX,
      { kind: 'chat', chat: 'c', view: 'chat' },
      { kind: 'agent', chat: 'c', agent: 'h1' },
    ] satisfies Route[]) {
      expect(isStream(route)).toBe(true)
    }
    for (const route of [
      { kind: 'history' },
      { kind: 'saved', session: 'a1' },
      { kind: 'settings' },
    ] satisfies Route[]) {
      expect(isStream(route)).toBe(false)
    }
  })
})

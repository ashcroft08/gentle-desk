// The card's ONE draft as VALUES (profile-management T6b, L20, L24): what a card
// holds while the user edits it, how many members it changed, whether the owner
// would keep it, and the bundle of writes it becomes - in the order T3 fixed, the
// profiles document first and the fallback chain after it. Plain data, so the card
// only draws a decision and these tests pin the decision itself.
import { describe, expect, it } from 'vitest'
import { agent, chain, definition } from '../test-support/chat-profile'
import {
  NO_DRAFT,
  beginFallback,
  changeCount,
  controlledFor,
  modeFor,
  rowOf,
  stepsFor,
  withControlled,
  withMode,
  withRow,
  withSteps,
  writable,
  writesOf,
} from './card-draft'

/** The card's profile: an orchestrator, a worker and one fallback. */
const TEAM = definition('team', {
  agents: [
    agent('orchestrator', 'anthropic/claude-sonnet-4', 'high'),
    agent('worker', 'openai/gpt-5-codex', null),
  ],
  chains: [chain('orchestrator', [{ model: 'anthropic/claude-haiku-4-5', thinking: 'low' }])],
})

/** A profile with no fallback at all, which is where one is created (L19). */
const BARE = definition('bare', {
  agents: [agent('orchestrator', null, null)],
  chains: [],
})

describe('the count of changed members', () => {
  it('is zero for a card nobody touched', () => {
    expect(changeCount(NO_DRAFT, TEAM)).toBe(0)
    expect(writesOf(NO_DRAFT, TEAM)).toEqual([])
    expect(writable(NO_DRAFT, TEAM)).toBe(true)
  })

  it('adds one per changed row, one for the fallback and one for the mode', () => {
    const haiku = { model: 'anthropic/claude-haiku-4-5', thinking: 'high' }
    const one = withRow(NO_DRAFT, 'orchestrator', haiku)
    expect(changeCount(one, TEAM)).toBe(1)

    const two = withMode(one, 'full-delegation')
    expect(changeCount(two, TEAM)).toBe(2)

    const three = withSteps(two, [{ model: 'openai/gpt-5-codex', thinking: '' }])
    expect(changeCount(three, TEAM)).toBe(3)
  })

  it('does not count a draft written back to what the store holds', () => {
    const same = withRow(NO_DRAFT, 'worker', { model: 'openai/gpt-5-codex', thinking: '' })
    expect(changeCount(same, TEAM)).toBe(0)
    expect(writesOf(same, TEAM)).toEqual([])

    const sameMode = withMode(NO_DRAFT, TEAM.mode)
    expect(changeCount(sameMode, TEAM)).toBe(0)
  })

  it('counts the controlled-engineering switch as its own member', () => {
    expect(controlledFor(NO_DRAFT, TEAM)).toBe(false)
    const on = withControlled(NO_DRAFT, true)
    expect(controlledFor(on, TEAM)).toBe(true)
    expect(changeCount(on, TEAM)).toBe(1)
    const same = withControlled(NO_DRAFT, TEAM.controlled_engineering)
    expect(changeCount(same, TEAM)).toBe(0)
  })

  it('counts a first fallback being created on a profile that records none', () => {
    const creating = withSteps(beginFallback(NO_DRAFT), [{ model: 'openai/gpt-5-codex', thinking: '' }])
    expect(changeCount(creating, BARE)).toBe(1)
  })
})

describe('what the card holds', () => {
  it('reads a row, a chain and a mode from the store until the user edits them', () => {
    expect(rowOf(NO_DRAFT, TEAM.agents[1])).toEqual({ model: 'openai/gpt-5-codex', thinking: '' })
    expect(stepsFor(NO_DRAFT, TEAM)).toEqual([{ model: 'anthropic/claude-haiku-4-5', thinking: 'low' }])
    expect(stepsFor(NO_DRAFT, BARE)).toEqual([])
    expect(modeFor(NO_DRAFT, TEAM)).toBe('organic')
  })

  it('gives a profile with no fallback one empty step to fill in', () => {
    const creating = beginFallback(NO_DRAFT)
    expect(creating.creating).toBe(true)
    expect(stepsFor(creating, BARE)).toEqual([{ model: '', thinking: '' }])
  })
})

describe('the bundle one Save sends', () => {
  it('writes the profiles document first and the fallback after it', () => {
    const draft = withSteps(
      withMode(
        withRow(NO_DRAFT, 'orchestrator', { model: 'anthropic/claude-haiku-4-5', thinking: 'high' }),
        'full-delegation',
      ),
      [{ model: 'openai/gpt-5-codex', thinking: 'high' }],
    )

    expect(writesOf(draft, TEAM)).toEqual([
      {
        kind: 'agent',
        agent: 'orchestrator',
        route: { model: 'anthropic/claude-haiku-4-5', thinking: 'high' },
      },
      { kind: 'mode', mode: 'full-delegation' },
      {
        kind: 'chain',
        agent: 'orchestrator',
        steps: [{ model: 'openai/gpt-5-codex', thinking: 'high' }],
      },
    ])
  })

  it('writes the mode and controlled engineering in the profiles document before the fallback', () => {
    const draft = withSteps(withControlled(withMode(NO_DRAFT, 'full-delegation'), true), [
      { model: 'openai/gpt-5-codex', thinking: 'high' },
    ])

    expect(writesOf(draft, TEAM)).toEqual([
      { kind: 'mode', mode: 'full-delegation' },
      { kind: 'controlled', controlled_engineering: true },
      {
        kind: 'chain',
        agent: 'orchestrator',
        steps: [{ model: 'openai/gpt-5-codex', thinking: 'high' }],
      },
    ])
  })

  it('creates the fallback under the orchestrator`s own key when the profile holds none', () => {
    const creating = withSteps(beginFallback(NO_DRAFT), [
      { model: 'openai/gpt-5-codex', thinking: '' },
    ])

    expect(writesOf(creating, BARE)).toEqual([
      { kind: 'new-chain', key: 'orchestrator', steps: [{ model: 'openai/gpt-5-codex', thinking: null }] },
    ])
  })

  it('carries a cleared cell as no value at all', () => {
    const cleared = withRow(NO_DRAFT, 'worker', { model: '', thinking: 'low' })
    expect(writesOf(cleared, TEAM)).toEqual([
      { kind: 'agent', agent: 'worker', route: { model: null, thinking: 'low' } },
    ])
  })
})

describe('a draft the owner would refuse', () => {
  it('is not writable: a model gentle-pi would not take, or a chain it would not keep', () => {
    const unsafe = withRow(NO_DRAFT, 'worker', { model: 'not a model', thinking: '' })
    expect(writable(unsafe, TEAM)).toBe(false)

    const empty = withSteps(NO_DRAFT, [{ model: '', thinking: '' }])
    expect(writable(empty, TEAM)).toBe(false)

    const repeated = withSteps(NO_DRAFT, [
      { model: 'openai/gpt-5-codex', thinking: '' },
      { model: 'openai/gpt-5-codex', thinking: '' },
    ])
    expect(writable(repeated, TEAM)).toBe(false)
  })

  it('accepts the seven efforts and every model id gentle-pi writes', () => {
    const fine = withMode(withRow(NO_DRAFT, 'worker', { model: 'openai/gpt-5-codex', thinking: 'max' }), 'organic')
    expect(writable(fine, TEAM)).toBe(true)
  })
})

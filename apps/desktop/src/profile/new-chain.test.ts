// The NEW-CHAIN rules (profile-management T2, S3, S4): which keys the dialog
// offers, and when its one step is a chain the owner would keep. The decisions
// are plain data, so they are pinned here rather than through a component.
import { describe, expect, it } from 'vitest'
import { WIDE_KEY, firstFreeKey, keyChoices, newChainProblem } from './new-chain'

describe('the keys a new chain may be created under', () => {
  it('offers the profile-wide key first, then every agent the profile records', () => {
    expect(keyChoices(['orchestrator', 'worker'], [])).toEqual([
      { key: WIDE_KEY, taken: false },
      { key: 'orchestrator', taken: false },
      { key: 'worker', taken: false },
    ])
    expect(WIDE_KEY).toBe('*')
  })

  it('marks the keys that already hold a chain, and offers them all the same', () => {
    // Every key is listed, taken or not: the user has to see WHY one cannot be
    // picked, and hiding it would read as a key that does not exist.
    expect(keyChoices(['orchestrator', 'worker'], ['*', 'worker'])).toEqual([
      { key: WIDE_KEY, taken: true },
      { key: 'orchestrator', taken: false },
      { key: 'worker', taken: true },
    ])
  })

  it('seeds the dialog with the first free key, and with none when all are taken', () => {
    expect(firstFreeKey(keyChoices(['a', 'b'], ['*']))).toBe('a')
    expect(firstFreeKey(keyChoices(['a'], ['*', 'a']))).toBeNull()
  })
})

describe('when the new-chain dialog may be saved', () => {
  it('refuses a key nobody chose, and says a taken one is why when none is free', () => {
    const free = keyChoices(['orchestrator'], [])
    expect(newChainProblem(null, 'openai/gpt-next', free)).toEqual({ kind: 'no-key' })

    // Every key is taken: the honest reason is that one of them is, not that the
    // user failed to choose.
    const all = keyChoices(['orchestrator'], ['*', 'orchestrator'])
    expect(newChainProblem(null, 'openai/gpt-next', all)).toEqual({ kind: 'taken', key: '*' })
  })

  it('refuses a key a chain already holds', () => {
    expect(newChainProblem('*', 'openai/gpt-next', keyChoices([], ['*']))).toEqual({
      kind: 'taken',
      key: '*',
    })
  })

  it('refuses a first step with no model', () => {
    const choices = keyChoices(['orchestrator'], ['*'])
    expect(newChainProblem('orchestrator', '', choices)).toEqual({ kind: 'no-model' })
    expect(newChainProblem('orchestrator', '   ', choices)).toEqual({ kind: 'no-model' })
  })

  it('accepts a free key with a model, whatever the level is', () => {
    expect(
      newChainProblem('orchestrator', 'openai/gpt-next', keyChoices(['orchestrator'], ['*'])),
    ).toBeNull()
    expect(newChainProblem(WIDE_KEY, 'openai/gpt-next', keyChoices([], []))).toBeNull()
  })
})

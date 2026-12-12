// The Profile tab's agent-row draft rules (profiles-editor T4): the pair is the
// row's WHOLE route, a cleared cell is `null` and never an empty string, and the
// validation is the READER's own, so the page can never ask the shell for a
// document gentle-pi would refuse.
import { describe, expect, it } from 'vitest'
import type { ModelChoiceView as Model } from '../contract/bindings'
import {
  THINKING_LEVELS,
  agentProblem,
  draftOf,
  modelChoices,
  modelIdOf,
  routeOf,
  sameRoute,
  withModel,
  withThinking,
} from './agent-draft'

/** One choice of the app's own catalog, as the composer's chip receives it. */
function choice(provider: string, modelId: string, name = modelId): Model {
  return { provider, model_id: modelId, name, reasoning: true }
}

describe('the route one row is edited as', () => {
  it('reads the store row into two text cells', () => {
    expect(draftOf({ model: 'openai/gpt-5', thinking: 'high' })).toEqual({
      model: 'openai/gpt-5',
      thinking: 'high',
    })
    expect(draftOf({ model: null, thinking: null })).toEqual({ model: '', thinking: '' })
  })

  it('writes an empty cell as NO value, never as an empty string', () => {
    expect(routeOf({ model: 'openai/gpt-5', thinking: 'high' })).toEqual({
      model: 'openai/gpt-5',
      thinking: 'high',
    })
    expect(routeOf({ model: '', thinking: '' })).toEqual({ model: null, thinking: null })
    expect(routeOf({ model: '', thinking: 'low' })).toEqual({ model: null, thinking: 'low' })
  })

  it('round-trips the row the store holds', () => {
    const stored = { model: 'anthropic/claude-sonnet-4', thinking: 'medium' }
    expect(routeOf(draftOf(stored))).toEqual(stored)
  })

  it('knows a draft that says exactly what the store holds', () => {
    expect(sameRoute({ model: 'a/b', thinking: 'low' }, { model: 'a/b', thinking: 'low' })).toBe(true)
    expect(sameRoute({ model: 'a/b', thinking: '' }, { model: 'a/b', thinking: 'low' })).toBe(false)
    expect(sameRoute({ model: '', thinking: '' }, { model: null, thinking: null })).toBe(true)
    expect(sameRoute({ model: 'a/b', thinking: 'low' }, { model: null, thinking: 'low' })).toBe(false)
  })

  it('keeps the other cell when one is edited', () => {
    const start = { model: 'a/b', thinking: 'low' }
    expect(withModel(start, 'c/d')).toEqual({ model: 'c/d', thinking: 'low' })
    expect(withThinking(start, 'max')).toEqual({ model: 'a/b', thinking: 'max' })
  })
})

describe('the id a catalog choice stands for', () => {
  it('spells provider and model id exactly as the chip does', () => {
    expect(modelIdOf(choice('openai', 'gpt-5-codex'))).toBe('openai/gpt-5-codex')
    expect(modelIdOf(choice('openrouter', 'anthropic/claude-sonnet-4'))).toBe(
      'openrouter/anthropic/claude-sonnet-4',
    )
  })
})

describe('the model cell`s choices', () => {
  it('keeps the id it stores and adds the name it draws, with the provider as hint', () => {
    expect(modelChoices([choice('openai', 'gpt-5-codex', 'GPT-5 Codex')])).toEqual([
      { value: 'openai/gpt-5-codex', label: 'GPT-5 Codex', hint: 'openai' },
    ])
    expect(modelChoices([])).toEqual([])
  })
})

describe('the reader rules the draft is checked against', () => {
  it('accepts the seven efforts the reader knows, in its own order', () => {
    expect(THINKING_LEVELS).toEqual(['off', 'minimal', 'low', 'medium', 'high', 'xhigh', 'max'])
    for (const level of THINKING_LEVELS) {
      expect(agentProblem({ model: 'a/b', thinking: level })).toBeNull()
    }
  })

  it('accepts a cleared cell: emptying a cell is how a value is removed', () => {
    expect(agentProblem({ model: '', thinking: '' })).toBeNull()
    expect(agentProblem({ model: '', thinking: 'low' })).toBeNull()
    expect(agentProblem({ model: 'a/b', thinking: '' })).toBeNull()
  })

  it('refuses a model with a character a model id cannot carry', () => {
    expect(agentProblem({ model: 'openai/gpt 5', thinking: '' })).toEqual({
      kind: 'unsafe-model',
      model: 'openai/gpt 5',
    })
    expect(agentProblem({ model: 'a/b#1', thinking: '' })).toEqual({
      kind: 'unsafe-model',
      model: 'a/b#1',
    })
  })

  it('accepts the punctuation a real model id carries', () => {
    expect(agentProblem({ model: 'a.b_c~d:e@f+g/h%i-j', thinking: '' })).toBeNull()
  })

  it('refuses an effort the reader does not know', () => {
    expect(agentProblem({ model: 'a/b', thinking: 'ultra' })).toEqual({
      kind: 'unknown-thinking',
      thinking: 'ultra',
    })
    // The reader's levels are the owner's spelling: case matters.
    expect(agentProblem({ model: 'a/b', thinking: 'HIGH' })).toEqual({
      kind: 'unknown-thinking',
      thinking: 'HIGH',
    })
  })
})

// The route picker's own rules (profile-management L11 a): which choices a typed
// search keeps and where the highlighted row stands. One test per rule the
// search owes the user, through the functions the component calls.
import { describe, expect, it } from 'vitest'
import {
  activeAt,
  choiceLabel,
  filterChoices,
  labelOf,
  moveActive,
  type RouteChoice,
} from './route-filter'

/** One catalog, with the providers the search must read as well as the ids. */
const CATALOG: RouteChoice[] = [
  { value: 'anthropic/claude-haiku-4-5', hint: 'anthropic' },
  { value: 'commandcode/glm-5', hint: 'commandcode' },
  { value: 'deepseek/deepseek-chat', hint: 'deepseek' },
  { value: 'openai/gpt-5-codex', hint: 'openai' },
]

describe('the choices a typed search keeps', () => {
  it('keeps every choice while nothing is typed, and trims the field', () => {
    expect(filterChoices(CATALOG, '')).toEqual(CATALOG)
    expect(filterChoices(CATALOG, '   ')).toEqual(CATALOG)
  })

  it('narrows on the model id, whatever the case the user types', () => {
    expect(filterChoices(CATALOG, 'glm')).toEqual([CATALOG[1]])
    expect(filterChoices(CATALOG, 'GLM')).toEqual([CATALOG[1]])
    expect(filterChoices(CATALOG, 'codex')).toEqual([CATALOG[3]])
  })

  it('narrows on the provider hint drawn beside the id', () => {
    expect(filterChoices(CATALOG, 'deepseek')).toEqual([CATALOG[2]])
    expect(filterChoices(CATALOG, 'commandcode')).toEqual([CATALOG[1]])
    expect(filterChoices(CATALOG, 'Anthropic')).toEqual([CATALOG[0]])
  })

  it('answers nothing at all when nothing matches', () => {
    expect(filterChoices(CATALOG, 'zzz')).toEqual([])
  })

  it('reads a choice that carries no hint without failing', () => {
    expect(filterChoices([{ value: 'high' }, { value: 'low' }], 'high')).toEqual([{ value: 'high' }])
  })
})

/**
 * The catalog as the profile tab receives it: the display name the chat's own
 * picker draws, the id the cell stores, the provider beside it. The maintainer's
 * own examples - "opus", "sonnet-5-5", "claude-bridge" - all find one.
 */
const NAMED: RouteChoice[] = [
  { value: 'claude-bridge/claude-opus-5-5', label: 'Claude Opus 5.5 1M', hint: 'claude-bridge' },
  { value: 'claude-bridge/claude-sonnet-5-5', label: 'Claude Sonnet 5.5', hint: 'claude-bridge' },
  { value: 'commandcode/glm-5', label: 'GLM 5', hint: 'commandcode' },
  // A catalog that reports no name at all: the id is what there is to draw.
  { value: 'deepseek/deepseek-chat', label: '', hint: 'deepseek' },
]

describe('what one choice draws', () => {
  it('draws the catalog name, never the id, when the catalog has a name', () => {
    expect(choiceLabel(NAMED[0])).toBe('Claude Opus 5.5 1M')
    expect(choiceLabel(NAMED[2])).toBe('GLM 5')
  })

  it('falls back to the id when the name is empty or absent', () => {
    expect(choiceLabel(NAMED[3])).toBe('deepseek/deepseek-chat')
    expect(choiceLabel({ value: 'high' })).toBe('high')
  })

  it('answers the stored cell with the catalog name, and an unknown id as itself', () => {
    expect(labelOf(NAMED, 'claude-bridge/claude-sonnet-5-5')).toBe('Claude Sonnet 5.5')
    // A model the catalog does not hold (an auth that did not resolve) is drawn
    // as the id it stores - never blank, never invented.
    expect(labelOf(NAMED, 'ghost/unknown-model')).toBe('ghost/unknown-model')
    expect(labelOf(NAMED, '')).toBe('')
  })
})

describe('the search reads the name as well as the id and the provider', () => {
  it('finds a model by its catalog name', () => {
    expect(filterChoices(NAMED, 'opus')).toEqual([NAMED[0]])
    expect(filterChoices(NAMED, 'GLM 5')).toEqual([NAMED[2]])
    expect(filterChoices(NAMED, 'opus 5.5')).toEqual([NAMED[0]])
  })

  it('finds it by the id the cell stores', () => {
    expect(filterChoices(NAMED, 'sonnet-5-5')).toEqual([NAMED[1]])
    expect(filterChoices(NAMED, 'deepseek-chat')).toEqual([NAMED[3]])
  })

  it('finds every model behind a provider', () => {
    expect(filterChoices(NAMED, 'claude-bridge')).toEqual([NAMED[0], NAMED[1]])
  })
})

describe('the highlighted row', () => {
  it('stays inside the visible list, and is `-1` when there is none', () => {
    expect(activeAt([], 3)).toBe(-1)
    expect(activeAt(CATALOG, 9)).toBe(3)
    expect(activeAt(CATALOG, -2)).toBe(0)
    expect(activeAt(CATALOG, 1)).toBe(1)
  })

  it('moves by one and stops at either end rather than wrapping', () => {
    expect(moveActive(CATALOG, 0, 1)).toBe(1)
    expect(moveActive(CATALOG, 1, -1)).toBe(0)
    expect(moveActive(CATALOG, 0, -1)).toBe(0)
    expect(moveActive(CATALOG, 3, 1)).toBe(3)
    expect(moveActive([], 0, 1)).toBe(-1)
  })
})

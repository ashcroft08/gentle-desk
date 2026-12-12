// The route picker's own rules (profile-management L11 a): which choices a typed
// search keeps and where the highlighted row stands. One test per rule the
// search owes the user, through the functions the component calls.
import { describe, expect, it } from 'vitest'
import { activeAt, filterChoices, moveActive, type RouteChoice } from './route-filter'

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

// What a rename, a duplicate or a delete drags with it, as pure values
// (profile-management T3, S5, S9).
//
// The dialogs must say, BEFORE the user confirms, which of the three neighbours
// the action will touch - its chains, the pin that names it, the global default -
// and that answer has to come from the stores the tab already drew, never from a
// guess. So the arithmetic lives here, where a test reads it as a value instead of
// a click, and the components only draw what it answers.
import { describe, expect, it } from 'vitest'
import { FAST, TEAM, chatProfile, definition, pinLayer, pins } from '../test-support/chat-profile'
import {
  DEFAULT_NONE,
  canDelete,
  copyNameFor,
  defaultChoices,
  deleteHint,
  followsOf,
  noticeLine,
  pinLayersNaming,
} from './manage'
import { manageCopy } from './manage-copy'

/** The English words, as the line is drawn. */
const copy = manageCopy('en')

describe('what an action drags', () => {
  it('reads the chains from the profile the tab draws', () => {
    const view = chatProfile()
    expect(followsOf(TEAM, view).chains).toBe(true)
    expect(followsOf(definition('fresh', { chains: [] }), view).chains).toBe(false)
  })

  it('reads the pin layer that names the profile', () => {
    const view = chatProfile()
    expect(followsOf(FAST, view).pins).toEqual(['repo'])
    expect(pinLayersNaming(view, 'fast')).toEqual(['repo'])
  })

  it('reads EVERY pin layer that names it, in the store order', () => {
    // The read a rename whose pin step failed leaves behind: the profile is gone
    // from the store, and both layers still name it, so both are stale.
    const view = chatProfile({
      pins: {
        resolved: false,
        winner: null,
        layers: [
          pinLayer({ source: 'local', profile: 'fast', mark: 'stale' }),
          pinLayer({ source: 'repo', profile: 'fast', mark: 'stale' }),
        ],
        reason: null,
        worktree_unresolved: false,
      },
    })

    expect(
      pinLayersNaming(view, 'fast'),
      'both layers are moved or cleared by the runtime, so both are named here',
    ).toEqual(['local', 'repo'])
    expect(followsOf(FAST, view).pins).toEqual(['local', 'repo'])
  })

  it('names no layer when none names the profile', () => {
    const view = chatProfile()
    expect(followsOf(TEAM, view).pins).toEqual([])
    expect(pinLayersNaming(view, 'team')).toEqual([])
  })

  it('never names a layer that holds another profile', () => {
    const view = chatProfile({
      pins: pins('fast', {
        layers: [
          pinLayer({ source: 'local', profile: 'team' }),
          pinLayer({ source: 'repo', profile: 'fast', mark: 'winner' }),
        ],
      }),
    })

    expect(pinLayersNaming(view, 'fast')).toEqual(['repo'])
  })

  it('a pin this client cannot read is not claimed', () => {
    const view = chatProfile({
      pins: pins('fast', {
        winner: null,
        layers: [
          {
            source: 'repo',
            status: 'ok',
            profile: null,
            mark: null,
            outranked: true,
            writable: true,
          },
        ],
      }),
    })

    expect(
      pinLayersNaming(view, 'fast'),
      'a valid pin another layer outranks is not reported: the dialog never claims it',
    ).toEqual([])
  })

  it('reads the default from the store, and never from the used profile', () => {
    expect(followsOf(TEAM, chatProfile()).isDefault).toBe(true)
    expect(followsOf(FAST, chatProfile()).isDefault).toBe(false)
    expect(followsOf(FAST, chatProfile({ default_profile: 'fast' })).isDefault).toBe(true)
  })

  it('counts the agent rows the profile carries', () => {
    expect(followsOf(TEAM, chatProfile()).agents).toBe(3)
  })
})

describe('the profiles a delete can pick as the new default', () => {
  it('offers every other profile the store defines, and never the one going', () => {
    expect(defaultChoices(chatProfile(), 'team')).toEqual(['fast'])
  })

  it('offers nothing when the deleted profile is the only one', () => {
    expect(defaultChoices(chatProfile({ profiles: [TEAM] }), 'team')).toEqual([])
  })
})

describe('the name a duplicate is offered', () => {
  it('suggests the source name plus the word, in the language of the page', () => {
    expect(copyNameFor('team', TEAM_NAMES, 'copy')).toBe('team-copy')
    expect(copyNameFor('team', TEAM_NAMES, 'copia')).toBe('team-copia')
  })

  it('moves on until the name is one the store would keep', () => {
    const names = [...TEAM_NAMES, 'team-copy', 'team-copy-2']
    expect(copyNameFor('team', names, 'copy')).toBe('team-copy-3')
  })

  it('keeps the suggestion inside the pattern its own rule enforces', () => {
    const long = 'p'.repeat(64)
    expect(copyNameFor(long, [long], 'copy').length).toBe(64)
    expect(copyNameFor(long, [long], 'copia')).toMatch(/^p+-copia$/)
  })
})

describe('the one line an action that did not finish leaves', () => {
  it('names what was done and what was not, per action and per write', () => {
    expect(noticeLine(copy, { action: 'rename', step: 'profiles' })).toBe(
      'The profile was not renamed. Nothing was written.',
    )
    expect(noticeLine(copy, { action: 'rename', step: 'chains' })).toBe(
      'Renamed, but its chains could not be moved: they are still stored under the old name in the fallbacks file.',
    )
    expect(noticeLine(copy, { action: 'rename', step: 'pin' })).toBe(
      'Renamed, but the pin still names the old profile: it is drawn stale in this tab.',
    )
    expect(noticeLine(copy, { action: 'delete', step: 'chains' })).toBe(
      'Deleted, but its chains could not be removed: they are still stored under the old name in the fallbacks file.',
    )
    expect(noticeLine(copy, { action: 'delete', step: 'pin' })).toBe(
      'Deleted, but a pin still names it: it is drawn stale in this tab.',
    )
    expect(noticeLine(copy, { action: 'duplicate', step: 'profiles' })).toBe(
      'The profile was not duplicated. Nothing was written.',
    )
    expect(
      noticeLine(copy, { action: 'duplicate', step: 'chains' }),
      'a duplicate makes ONE write, so any other step still says it was not duplicated',
    ).toBe('The profile was not duplicated. Nothing was written.')
  })

  it('never promises a retry the tab cannot perform', () => {
    for (const action of ['rename', 'duplicate', 'delete'] as const) {
      for (const step of ['profiles', 'chains', 'pin'] as const) {
        expect(noticeLine(copy, { action, step }), `${action}/${step}`).not.toMatch(/retry/i)
        expect(
          noticeLine(manageCopy('es'), { action, step }),
          `${action}/${step} in Spanish`,
        ).not.toMatch(/reintentar/i)
      }
    }
  })

  it('says it in Spanish too', () => {
    const spanish = manageCopy('es')
    for (const action of ['rename', 'duplicate', 'delete'] as const) {
      for (const step of ['profiles', 'chains', 'pin'] as const) {
        expect(noticeLine(spanish, { action, step }), `${action}/${step}`).not.toBe(
          noticeLine(copy, { action, step }),
        )
      }
    }
  })
})

describe('whether a delete may be confirmed', () => {
  it('never without a profile left behind', () => {
    expect(canDelete([], true, null)).toBe(false)
    expect(canDelete([], false, 'fast')).toBe(false)
  })

  it('always for a profile that is not the default', () => {
    expect(canDelete(['fast'], false, null)).toBe(true)
  })

  it('only with a chosen replacement for the default (L11 b)', () => {
    expect(canDelete(['fast'], true, null)).toBe(false)
    expect(canDelete(['fast'], true, 'gone'), 'a name the store does not keep').toBe(false)
    expect(canDelete(['fast'], true, 'fast')).toBe(true)
  })

  it('asks for the replacement in one line, and stops asking once one is chosen', () => {
    expect(deleteHint(copy, ['fast'], true, null)).toBe(copy.deleteNeedsDefault)
    expect(deleteHint(copy, ['fast'], true, 'fast')).toBe(null)
    expect(deleteHint(copy, ['fast'], false, null), 'not the default: nothing to ask').toBe(null)
    expect(deleteHint(copy, [], true, null), 'the only profile says it another way').toBe(null)
  })

  it('keeps the picker\'s empty value out of the profile names', () => {
    expect(DEFAULT_NONE).toBe('')
  })
})

/** The names the store records in the fixture, plus the one a test adds. */
const TEAM_NAMES = ['team', 'fast']

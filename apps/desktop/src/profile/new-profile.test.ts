// The create form's rule (profile-management T1, S1, S4): the store's own
// pattern, the three reserved names, and a name the document already records -
// the same answers the Rust half gives
// (`crates/gentle-core/src/rpc/config_store/profile.rs`), so the button is
// disabled exactly when the write would be refused. One test per edge.
import { describe, expect, it } from 'vitest'
import {
  PROFILE_NAME_MAX,
  RESERVED_PROFILE_NAMES,
  newProfileAcceptable,
  newProfileProblem,
} from './new-profile'

/** A name of exactly `length` characters: letters only, so nothing else of the
 * pattern can be the reason a case is refused. */
function nameOf(length: number): string {
  return 'p'.repeat(length)
}

describe('the name the store would keep', () => {
  it('accepts a slug of letters, digits, dots, dashes and underscores', () => {
    for (const name of ['a', 'A9', 'team', 'team.v2', 'team-2_x', '9lives']) {
      expect(newProfileProblem(name, []), name).toBeNull()
    }
  })

  it('accepts 63 and 64 characters and refuses one more', () => {
    expect(newProfileProblem(nameOf(PROFILE_NAME_MAX), [])).toBeNull()
    expect(newProfileProblem(nameOf(63), [])).toBeNull()
    expect(newProfileProblem(nameOf(PROFILE_NAME_MAX + 1), [])).toEqual({
      kind: 'too-long',
      length: 65,
    })
  })
})

describe('the names the store refuses', () => {
  it('refuses an empty name', () => {
    expect(newProfileProblem('', [])).toEqual({ kind: 'blank' })
  })

  it('refuses a name that does not start with a letter or a digit', () => {
    expect(newProfileProblem('.hidden', [])).toEqual({ kind: 'first-char', first: '.' })
    expect(newProfileProblem('-team', [])).toEqual({ kind: 'first-char', first: '-' })
    expect(newProfileProblem('_team', [])).toEqual({ kind: 'first-char', first: '_' })
  })

  it('refuses a character the pattern does not carry', () => {
    expect(newProfileProblem('team two', [])).toEqual({ kind: 'unsafe-char', character: ' ' })
    expect(newProfileProblem('team/2', [])).toEqual({ kind: 'unsafe-char', character: '/' })
    // An accented letter is not one of the pattern's characters, and it counts
    // as two bytes of the length the store measures.
    expect(newProfileProblem('equipo-ñ', [])).toEqual({ kind: 'unsafe-char', character: 'ñ' })
    expect(newProfileProblem('ñ'.repeat(40), [])).toEqual({ kind: 'too-long', length: 80 })
  })

  it('refuses the three names every record already has', () => {
    expect(RESERVED_PROFILE_NAMES).toEqual(['__proto__', 'constructor', 'prototype'])
    for (const name of RESERVED_PROFILE_NAMES) {
      expect(newProfileProblem(name, []), name).toEqual({ kind: 'reserved', name })
    }
  })

  it('refuses a name the document already records', () => {
    expect(newProfileProblem('team', ['team', 'fast'])).toEqual({ kind: 'taken', name: 'team' })
    expect(newProfileProblem('fresh', ['team', 'fast'])).toBeNull()
    expect(newProfileAcceptable('team', ['team'])).toBe(false)
    expect(newProfileAcceptable('fresh', ['team'])).toBe(true)
  })
})

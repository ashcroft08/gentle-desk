// The create dialog's words (profile-management T1): one dictionary per language
// and a builder that answers the whole object (D4), spread into the tab's
// `ProfileCopy` so a component names one object and a language change redraws the
// whole tab in one tick. The English column is the artboard's voice, short so
// Spanish fits; the Spanish one is the app's own neutral Spanish - no voseo, no
// regionalisms - and keeps its accents.
//
// One test per line that says something a reader would notice: the sentence that
// the definition is NOT applied, the rule in plain words, and one error line per
// reason a name is refused.
import { describe, expect, it } from 'vitest'
import { CREATE_ENGLISH, CREATE_SPANISH, createCopy } from './create-copy'
import type { NewProfileProblem } from './new-profile'

/** Every line of one language, read the way the dialog reads it. */
function words(language: 'en' | 'es') {
  const copy = createCopy(language)
  return {
    newProfile: copy.newProfile,
    title: copy.title,
    sub: copy.sub('team'),
    subNone: copy.sub(null),
    nameLabel: copy.nameLabel,
    rule: copy.rule,
    ruleTaken: copy.ruleTaken,
    blank: copy.error({ kind: 'blank' }),
    tooLong: copy.error({ kind: 'too-long', length: 65 }),
    firstChar: copy.error({ kind: 'first-char', first: '.' }),
    unsafeChar: copy.error({ kind: 'unsafe-char', character: ' ' }),
    reserved: copy.error({ kind: 'reserved', name: '__proto__' }),
    taken: copy.error({ kind: 'taken', name: 'team' }),
    why: copy.why,
    save: copy.save,
    cancel: copy.cancel,
    saving: copy.saving,
    notSaved: copy.notSaved,
  }
}

describe('the create dialog copy', () => {
  it('draws the English words the dialog draws', () => {
    expect(words('en')).toEqual({
      newProfile: 'New profile',
      title: 'New profile',
      sub: 'It starts empty: no agents and no chain. The definition is stored and NOT applied: this chat keeps using team.',
      subNone:
        'It starts empty: no agents and no chain. The definition is stored and NOT applied: this chat keeps the profile it uses.',
      nameLabel: 'Name',
      rule: 'Letters, digits, dot, dash and underscore. It starts with a letter or a digit. Up to 64 characters.',
      ruleTaken: 'It cannot be a name that already exists either.',
      blank: 'Type a name: a profile cannot be created without one.',
      tooLong: 'A profile name has at most 64 characters, and this one has 65.',
      firstChar: 'A name starts with a letter or a digit, not with ".".',
      unsafeChar: 'A name has no spaces: only letters, digits, dot, dash and underscore.',
      reserved: '__proto__ is a name the store keeps for itself.',
      taken: 'A profile named team already exists.',
      why: 'You can add its agents and chains in this same tab as soon as it exists.',
      save: 'Save',
      cancel: 'Cancel',
      saving: 'Saving...',
      notSaved: 'The profile could not be created. Nothing was written.',
    })
  })

  it('says the definition is stored and never applied, in both languages', () => {
    for (const language of ['en', 'es'] as const) {
      const copy = createCopy(language)
      expect(copy.sub('team'), language).toContain('team')
      expect(copy.sub(null), language).not.toContain('team')
      expect(copy.sub('team'), language).not.toBe(copy.sub(null))
    }
    expect(CREATE_ENGLISH.sub('team')).toContain('NOT applied')
    expect(CREATE_SPANISH.sub('team')).toContain('no se aplica')
  })

  it('names the rule in plain words rather than the pattern', () => {
    expect(CREATE_ENGLISH.rule).not.toContain('^')
    expect(CREATE_SPANISH.rule).not.toContain('^')
    expect(CREATE_ENGLISH.rule).toContain('64')
    expect(CREATE_SPANISH.rule).toContain('64')
  })

  it('gives every refusal its own line, and says it in Spanish too', () => {
    const problems: NewProfileProblem[] = [
      { kind: 'blank' },
      { kind: 'too-long', length: 65 },
      { kind: 'first-char', first: '.' },
      { kind: 'unsafe-char', character: ' ' },
      { kind: 'reserved', name: '__proto__' },
      { kind: 'taken', name: 'team' },
    ]
    const english = problems.map((problem) => CREATE_ENGLISH.error(problem))
    const spanish = problems.map((problem) => CREATE_SPANISH.error(problem))
    expect(new Set(english).size).toBe(problems.length)
    expect(new Set(spanish).size).toBe(problems.length)
    for (const [index, line] of spanish.entries()) {
      expect(line, `${problems[index].kind}`).not.toBe(english[index])
    }
  })

  it('has nothing left in English in the Spanish column', () => {
    const english = words('en')
    const spanish = words('es')

    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const key of Object.keys(english) as (keyof typeof english)[]) {
      expect(spanish[key], key).not.toBe(english[key])
    }
  })
})

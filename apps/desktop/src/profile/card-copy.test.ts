// The card's foot and its one draft, in both languages (profile-management T6b,
// L24, L26): the exact lines the maintainer's rulings turn into evidence on screen
// are pinned here, so no later edit can soften them. The rest is the house's rule
// that every word is translated and nothing is left in English.
import { describe, expect, it } from 'vitest'
import { CARD_ENGLISH, CARD_SPANISH, cardCopy } from './card-copy'

describe('the card`s own words', () => {
  it('pins the visible line that says saving applies to this chat', () => {
    expect(CARD_SPANISH.appliesOnSave).toBe('Se aplican en este chat al guardar.')
    expect(CARD_ENGLISH.appliesOnSave).toBe('Applied to this chat when you save.')
  })

  it('pins the line of an apply that failed after the save succeeded', () => {
    expect(CARD_SPANISH.savedNotApplied).toBe(
      'El perfil se guardó, pero este chat no se actualizó.',
    )
    expect(CARD_ENGLISH.savedNotApplied).toBe(
      'The profile was saved, but this chat was not updated.',
    )
  })

  it('counts the card`s changes, singular at one', () => {
    expect(CARD_ENGLISH.unsaved(1)).toBe('1 unsaved change')
    expect(CARD_ENGLISH.unsaved(3)).toBe('3 unsaved changes')
    expect(CARD_SPANISH.unsaved(1)).toBe('1 cambio sin guardar')
    expect(CARD_SPANISH.unsaved(3)).toBe('3 cambios sin guardar')
  })

  it('names the three actions, and the one that also uses the profile', () => {
    expect(CARD_ENGLISH.save).toBe('Save changes')
    expect(CARD_SPANISH.save).toBe('Guardar cambios')
    expect(CARD_ENGLISH.use).toBe('Use in this chat')
    expect(CARD_SPANISH.use).toBe('Usar en este chat')
    expect(CARD_ENGLISH.saveAndUse).toBe('Save and use in this chat')
    expect(CARD_SPANISH.saveAndUse).toBe('Guardar y usar en este chat')
  })

  it('translates every word: nothing is left in English', () => {
    const english = cardCopy('en')
    const spanish = cardCopy('es')
    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const key of Object.keys(english) as (keyof typeof CARD_ENGLISH)[]) {
      expect(spanish[key], key).not.toBe(english[key])
    }
  })

  it('explains what each action touches, in both languages', () => {
    for (const copy of [CARD_ENGLISH, CARD_SPANISH]) {
      for (const tip of [copy.tipCancel, copy.tipSaveUsed, copy.tipSaveOther, copy.tipUse, copy.tipSaveAndUse]) {
        expect(tip.length).toBeGreaterThan(20)
      }
    }
    // The applied result is what "Use in this chat" applies, never the draft.
    expect(CARD_ENGLISH.tipUse).toContain('saved')
    expect(CARD_SPANISH.tipUse).toContain('guardado')
  })
})

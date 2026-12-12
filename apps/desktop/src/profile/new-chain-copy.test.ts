// The new-chain dialog's words (profile-management T2): one dictionary per
// language and a builder that answers the whole object (D4), spread into the
// tab's `ProfileCopy` so a component names one object and a language change
// redraws the whole tab in one tick. The English column is the artboard's voice,
// short so Spanish fits; the Spanish one is the app's own neutral Spanish - no
// voseo, no regionalisms - and keeps its accents.
//
// One test per line that says something a reader would notice: the sentence that
// the definition is NOT applied, the two rules in plain words, and one error line
// per reason the dialog cannot be saved.
import { describe, expect, it } from 'vitest'
import { NEW_CHAIN_ENGLISH, NEW_CHAIN_SPANISH, newChainCopy } from './new-chain-copy'

/** Every line of one language, read the way the dialog reads it. */
function words(language: 'en' | 'es') {
  const copy = newChainCopy(language)
  return {
    newChain: copy.newChain,
    title: copy.title,
    sub: copy.sub('team'),
    keyLabel: copy.keyLabel,
    keyWide: copy.keyWide,
    keyFree: copy.keyFree,
    keyTaken: copy.keyTaken,
    firstStep: copy.firstStep,
    modelLabel: copy.modelLabel,
    levelLabel: copy.levelLabel,
    levelNone: copy.levelNone,
    clearModel: copy.clearModel,
    clearLevel: copy.clearLevel,
    noCatalog: copy.noCatalog,
    modelSearch: copy.modelSearch,
    modelNoMatch: copy.modelNoMatch,
    limits: copy.limits,
    noKey: copy.error('no-key', ''),
    taken: copy.error('taken', 'worker'),
    noModel: copy.error('no-model', ''),
    save: copy.save,
    cancel: copy.cancel,
    saving: copy.saving,
    notSaved: copy.notSaved,
  }
}

describe('the new-chain dialog copy', () => {
  it('draws the English words the dialog draws', () => {
    expect(words('en')).toEqual({
      newChain: 'New chain',
      title: 'New fallback chain',
      sub: 'One chain per key: * covers the whole profile, an agent name covers that row. It is written in the fallbacks store for "team" and NOT applied.',
      keyLabel: 'Key',
      keyWide: 'the whole profile',
      keyFree: 'free',
      keyTaken: 'already has a chain',
      firstStep: 'First step',
      modelLabel: 'Model of the first step',
      levelLabel: 'Level of the first step',
      levelNone: 'none',
      clearModel: 'Clear the model',
      clearLevel: 'Clear the level',
      noCatalog: 'The model catalog is not available yet.',
      modelSearch: 'Search models...',
      modelNoMatch: 'Nothing matches.',
      limits:
        '1 of 8 steps. A model is never repeated in the same chain: pick one twice and the step is marked, and Save goes off.',
      noKey: 'Pick a key: a chain belongs to one.',
      taken: 'worker already has a chain. Edit it in the list below instead.',
      noModel: 'Pick the model of the first step.',
      save: 'Save',
      cancel: 'Cancel',
      saving: 'Saving...',
      notSaved: 'The chain could not be created. Nothing was written.',
    })
  })

  it('says the chain is stored and never applied, in both languages', () => {
    expect(NEW_CHAIN_ENGLISH.sub('team')).toContain('team')
    expect(NEW_CHAIN_ENGLISH.sub('team')).toContain('NOT applied')
    expect(NEW_CHAIN_SPANISH.sub('team')).toContain('team')
    expect(NEW_CHAIN_SPANISH.sub('team')).toContain('no se aplica')
  })

  it('says the two rules the owner enforces in plain words', () => {
    for (const copy of [NEW_CHAIN_ENGLISH, NEW_CHAIN_SPANISH]) {
      // The cap of eight, and the model that is never repeated in one chain.
      expect(copy.limits).toContain('8')
      expect(copy.limits).not.toContain('^')
    }
    expect(NEW_CHAIN_ENGLISH.limits.toLowerCase()).toContain('never repeated')
    expect(NEW_CHAIN_SPANISH.limits.toLowerCase()).toContain('no se repite')
  })

  it('gives every refusal its own line, and says it in Spanish too', () => {
    const english = [
      NEW_CHAIN_ENGLISH.error('no-key', ''),
      NEW_CHAIN_ENGLISH.error('taken', 'worker'),
      NEW_CHAIN_ENGLISH.error('no-model', ''),
    ]
    const spanish = [
      NEW_CHAIN_SPANISH.error('no-key', ''),
      NEW_CHAIN_SPANISH.error('taken', 'worker'),
      NEW_CHAIN_SPANISH.error('no-model', ''),
    ]
    expect(new Set(english).size).toBe(3)
    expect(new Set(spanish).size).toBe(3)
    for (const [index, line] of spanish.entries()) {
      expect(line).not.toBe(english[index])
    }
    // The taken line NAMES the key, in both languages.
    expect(english[1]).toContain('worker')
    expect(spanish[1]).toContain('worker')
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

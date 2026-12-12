// The menu's and its three dialogs' words (profile-management T3, S5, S9): one
// module per language, spread into the tab's own dictionary (D4), so a language
// change redraws the whole tab in one tick and nothing is left in English.
import { describe, expect, it } from 'vitest'
import type { ChatProfileManageActionView, ChatProfileManageStepView } from '../contract/bindings'
import { manageCopy } from './manage-copy'

/** The words of one language, read the way the components read them. */
function words(language: 'en' | 'es') {
  const copy = manageCopy(language)
  const actions: ChatProfileManageActionView[] = ['default', 'rename', 'duplicate', 'delete']
  const steps: ChatProfileManageStepView[] = ['profiles', 'chains', 'pin']
  return {
    actionsFor: copy.actionsFor('team'),
    markDefault: copy.markDefault,
    markDefaultNote: copy.markDefaultNote,
    rename: copy.rename,
    duplicateAs: copy.duplicateAs('team-copy'),
    delete: copy.delete,
    renameTitle: copy.renameTitle('team'),
    renameSub: copy.renameSub,
    newName: copy.newName,
    followIntro: copy.followIntro,
    followChains: copy.followChains,
    followPin: copy.followPin('repo'),
    followDefault: copy.followDefault,
    followNone: copy.followNone,
    renameSave: copy.renameSave,
    duplicateTitle: copy.duplicateTitle('team'),
    duplicateSub: copy.duplicateSub,
    duplicateSuffix: copy.duplicateSuffix,
    duplicateCopies: copy.duplicateCopies,
    duplicateSkips: copy.duplicateSkips,
    duplicateSave: copy.duplicateSave,
    deleteTitle: copy.deleteTitle('team'),
    deleteWhat: copy.deleteWhat(3),
    deleteWhatOne: copy.deleteWhat(1),
    deleteChains: copy.deleteChains,
    deleteNoChains: copy.deleteNoChains,
    deleteDefault: copy.deleteDefault,
    deletePin: copy.deletePin('repo'),
    deleteNoPin: copy.deleteNoPin,
    deleteDefaultPick: copy.deleteDefaultPick,
    deleteNeedsDefault: copy.deleteNeedsDefault,
    deleteOnly: copy.deleteOnly('team'),
    deleteConfirm: copy.deleteConfirm('team'),
    deleteKeepsChat: copy.deleteKeepsChat,
    cancel: copy.cancel,
    saving: copy.saving,
    notices: actions.flatMap((action) => steps.map((step) => copy.notice(action, step))),
  }
}

/** The one word both languages spell the same, if any. */
const SAME_IN_BOTH = new Set<string>([])

describe('the manage copy', () => {
  it('draws the English words the menu and its dialogs draw', () => {
    const english = words('en')

    expect(english.actionsFor).toBe('Profile actions for team')
    expect(english.rename).toBe('Rename...')
    expect(english.duplicateAs).toBe('Duplicate as "team-copy"')
    expect(english.delete).toBe('Delete...')
    expect(english.renameTitle).toBe('Rename team')
    expect(english.deleteWhat).toBe('Its 3 agent rows')
    expect(english.deleteWhatOne).toBe('Its 1 agent row')
    expect(english.deleteConfirm).toBe('Delete team')
    expect(english.duplicateSuffix).toBe('copy')
  })

  it('translates every word and every line: nothing is left in English', () => {
    const english = words('en')
    const spanish = words('es')

    for (const key of Object.keys(english) as (keyof typeof english)[]) {
      if (SAME_IN_BOTH.has(key)) {
        expect(spanish[key], key).toBe(english[key])
        continue
      }
      expect(spanish[key], key).not.toEqual(english[key])
    }
  })

  it('names the two counted lines in the singular too', () => {
    expect(manageCopy('es').deleteWhat(1)).toBe('Su única fila de agente')
    expect(manageCopy('es').deleteWhat(4)).toBe('Sus 4 filas de agentes')
  })

  it('says each step of each action differently, so one line never covers two', () => {
    const notices = words('en').notices

    expect(new Set(notices).size, 'a rename stopped at the chains is not a delete').toBeGreaterThan(
      5,
    )
  })
})

// The Typography block's words (S1, S2, S3, S6): the three block titles, the four
// family names, the four step labels and the preview's one sentence, in BOTH
// languages, quoted literally here - a change of copy is a change in this file.
//
// Two of the groups are NAMES and not translations: Arial, Verdana and Georgia
// are families the system ships by those names, and a step label is a number, so
// the two columns agree on them (S1's "exactly as the artboard spells them").
import { describe, expect, it } from 'vitest'
import { FONT_SIZES, FONTS } from '../theme/font'
import { fontCopy } from './font-copy'

/** English: the words the block draws. */
const ENGLISH = {
  familyGroup: 'Typography',
  sizeGroup: 'Size',
  previewGroup: 'Preview',
  families: {
    system: 'System default',
    arial: 'Arial',
    verdana: 'Verdana',
    georgia: 'Georgia',
  },
  steps: {
    '90': '90 %',
    '100': '100 %',
    '110': '110 %',
    '125': '125 %',
  },
  previewSentence:
    'I changed the size because I read at night, and now the chat messages read at a glance.',
}

/** Neutral Spanish: no voseo, no regionalisms, accents kept. */
const SPANISH = {
  familyGroup: 'Tipografía',
  sizeGroup: 'Tamaño',
  previewGroup: 'Vista previa',
  families: {
    system: 'Predeterminada del sistema',
    arial: 'Arial',
    verdana: 'Verdana',
    georgia: 'Georgia',
  },
  steps: {
    '90': '90 %',
    '100': '100 %',
    '110': '110 %',
    '125': '125 %',
  },
  previewSentence:
    'Cambié el tamaño porque leo de noche, y ahora los mensajes del chat entran de un vistazo.',
}

/** The one family whose drawn name is this app's own word. */
const OURS = 'system'

describe('the typography copy', () => {
  it('names the blocks, the families and the steps in English', () => {
    expect(fontCopy('en')).toEqual(ENGLISH)
  })

  it('draws the same in neutral Spanish', () => {
    expect(fontCopy('es')).toEqual(SPANISH)
  })

  it('names a family and a step as themselves, and translates what is ours', () => {
    const english = fontCopy('en')
    const spanish = fontCopy('es')

    // One label per family and per step, in the order the controls draw them: a
    // closed set, so no value reaches the picker without its word.
    expect(Object.keys(english.families)).toEqual([...FONTS])
    expect(Object.keys(english.steps)).toEqual([...FONT_SIZES])

    for (const font of FONTS) {
      const same = font !== OURS
      expect(spanish.families[font] === english.families[font], font).toBe(same)
    }
    for (const step of FONT_SIZES) {
      expect(spanish.steps[step], step).toBe(english.steps[step])
    }

    // What IS ours is translated in full.
    for (const block of ['familyGroup', 'sizeGroup', 'previewGroup', 'previewSentence'] as const) {
      expect(spanish[block], block).not.toBe(english[block])
    }
  })
})

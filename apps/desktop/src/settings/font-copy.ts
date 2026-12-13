// The Typography block's words (S1, S2, S3, S6), in BOTH languages: the three
// block titles, the four family names, the four step labels and the preview's one
// sentence. The dialog is the section that changes the language, so these cannot
// be single constants: choosing one has to redraw them in the same tick.
//
// What does NOT move: Arial, Verdana and Georgia are the families the system
// ships by those names, and a step label is a number - a name and a figure are
// drawn as themselves in every language. Only "System default" and the three
// titles plus the sentence are words of this app.
//
// Shaped like `settings/copy.ts`: one dictionary per language and a builder that
// answers the whole object, so every entry stays a plain string (or a record of
// them) and no string-keyed lookup is introduced.
import type { FontSizeView, FontView, LanguageView } from '../contract/bindings'

/** The block's own words for one language. */
export interface FontCopy {
  /** The family picker's block title, and its button's own name. */
  familyGroup: string
  /** The size control's block title, and its group's own name. */
  sizeGroup: string
  /** The preview's block title. */
  previewGroup: string
  /** One label per family, in the picker's order. */
  families: Record<FontView, string>
  /** One label per step, drawn inside its cell. */
  steps: Record<FontSizeView, string>
  /** The one sentence the preview draws, in the current family and size. */
  previewSentence: string
}

/** English: the words the block draws, the families named as Windows names them. */
const ENGLISH: FontCopy = {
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
const SPANISH: typeof ENGLISH = {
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

/** The block's words in `language`, the whole dictionary at once. */
export function fontCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}

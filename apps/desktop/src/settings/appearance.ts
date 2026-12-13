// The Appearance section's live slice: the theme, the interface family and the
// base text size. The three travel together - the section draws them in one pane
// and the user changes all three from inside it - so the dialog takes them as ONE
// value, from the push, and never from the one read of the open (the snapshot
// carries them only for the record).
import type {
  FontSizeView,
  FontView,
  ThemeView,
  ViewState_Serialize as ViewState,
} from '../contract/bindings'

/** The three values the Appearance section draws, as the live push carries them. */
export interface Appearance {
  theme: ThemeView
  font: FontView
  font_size: FontSizeView
}

/**
 * The Appearance slice of one pushed view. A window whose state has not arrived
 * yet (or whose bridge could not answer) gets the defaults of a run that chose
 * nothing: the theme `index.html` names and the typography the stylesheet draws.
 */
export function appearanceFor(view: ViewState | null | undefined): Appearance {
  return {
    theme: view?.theme ?? 'system',
    font: view?.font ?? 'system',
    font_size: view?.font_size ?? '100',
  }
}

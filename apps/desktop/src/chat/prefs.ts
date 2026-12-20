// The app-wide preferences the shell's terminal and file surfaces draw
// (settings-improvements T2): the live Terminal and Files/Editor slices, kept
// together so the chat view carries one field and the two readers share one
// default. A payload written before the fields existed reads as the defaults.
import type {
  EditorPrefsView,
  TerminalPrefsView,
  ViewState_Serialize as ViewState,
} from '../contract/bindings'
import { DEFAULT_EDITOR_PREFS, DEFAULT_TERMINAL_PREFS } from '../settings/prefs'

/** The two preference slices the shell draws, live from the push. */
export type AppPrefsView = {
  terminal: TerminalPrefsView
  editor: EditorPrefsView
}

/** The pair of a run that chose none, or whose payload predates the fields. */
export const DEFAULT_APP_PREFS: AppPrefsView = {
  terminal: DEFAULT_TERMINAL_PREFS,
  editor: DEFAULT_EDITOR_PREFS,
}

/** The pair one pushed view carries. */
export function appPrefsOf(view: ViewState | null): AppPrefsView {
  return {
    terminal: view?.terminal_prefs ?? DEFAULT_TERMINAL_PREFS,
    editor: view?.editor_prefs ?? DEFAULT_EDITOR_PREFS,
  }
}

// The comparisons the pushed state needs, and the shell view a run carries before
// its first push. Rust rebuilds every slice on each push - a text delta included -
// so comparing identity would redraw the app for every delta, and ignoring a slice
// would never draw its answer. They live here, beside the view that asks for them,
// because `./view` sits at the house lint's line cap and these are plain rules.
import type {
  PanelView_Serialize as PanelView,
  ShellView_Serialize as ShellView,
  VoiceView_Serialize as VoiceView,
  WelcomeView_Serialize as WelcomeView,
} from '../contract/bindings'

/** Before the first push: no pi found, nothing chosen, nothing asked. */
export const NO_SHELL: ShellView = {
  pi_path: null,
  choice: null,
  ask: false,
  launcher_found: true,
  install: { type: 'Idle' },
  restart_needed: false,
}

/**
 * Whether two pushes say the same about the shell. By value, because every push
 * brings a new object: comparing identity would redraw the app on every text
 * delta, and ignoring it would never draw the answer to the welcome question.
 */
export function sameShell(a: ShellView, b: ShellView): boolean {
  return (
    a.pi_path === b.pi_path &&
    a.choice === b.choice &&
    a.ask === b.ask &&
    a.launcher_found === b.launcher_found &&
    a.restart_needed === b.restart_needed &&
    JSON.stringify(a.install) === JSON.stringify(b.install)
  )
}

/**
 * Whether two pushes say the same about view A (welcome-screen T2). By value,
 * because Rust builds the slice afresh on every push - a text delta included -
 * and it is three plain lists: identity would redraw the welcome for every delta.
 */
export function sameWelcome(a: WelcomeView | null, b: WelcomeView | null): boolean {
  return a === null || b === null ? a === b : JSON.stringify(a) === JSON.stringify(b)
}

/**
 * Whether two pushes say the same about the status panel (status-panel S4-S8). By
 * value for the same reason: the four sections are rebuilt on every push, so
 * identity would redraw the panel for every text delta, and a chat switch is a
 * different object that must be drawn.
 */
export function samePanel(a: PanelView | null, b: PanelView | null): boolean {
  return a === null || b === null ? a === b : JSON.stringify(a) === JSON.stringify(b)
}

/**
 * Whether two pushes say the same about voice (voice-dictation T2, S2). By value
 * for the reason the other slices are: Rust rebuilds the slice on every push, so
 * identity would redraw the composer for every text delta, and ignoring it would
 * never draw the transcript the child delivered once.
 */
export function sameVoice(a: VoiceView | null, b: VoiceView | null): boolean {
  return a === null || b === null ? a === b : JSON.stringify(a) === JSON.stringify(b)
}

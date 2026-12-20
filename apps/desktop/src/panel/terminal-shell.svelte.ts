// The Terminal panel's shell-level store (embedded-terminal T2): one store for
// the app's lifetime so folding the panel or switching views keeps sessions and
// terminal instances alive.
import { createTerminalState } from './terminal-state.svelte'

export const terminals = createTerminalState()

// The Run panel's shell-level store (embedded-run-panel T2): one store for the
// app's lifetime so toggling the panel or switching views keeps active commands
// streaming, plus the rail-to-panel tab mapping.
import type { RailPanelView } from './PanelRail.svelte'
import { createRunState } from './run-state.svelte'
import type { PanelTab } from './tabs'

export const runs = createRunState()

export function panelTabOf(view: RailPanelView): PanelTab {
  if (view === 'files') return 'changes'
  if (view === 'review') return 'review'
  return 'tasks'
}

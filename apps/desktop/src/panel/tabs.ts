// Which section of the status panel is open, and the ids its tablist and bodies
// name each other by (status-panel S1). The order is the approved artboard's
// (design/status-panel/01-panel.html): Cambios, Tareas, Agentes, Trabajos,
// Revisión. Plain data, so jsdom can test the walk itself while the component
// only draws a decision - the rule `chat/tabs.ts` already follows.
import type { IconName } from '../icons/shapes'
import type { RailPanelView } from './PanelRail.svelte'

/** The five sections of the panel. */
export type PanelTab = 'changes' | 'tasks' | 'agents' | 'jobs' | 'review'

/** The status-panel section the rail's Files / Review / Tasks views draw. */
export function panelTabOf(view: RailPanelView): PanelTab {
  if (view === 'files') return 'changes'
  if (view === 'review') return 'review'
  return 'tasks'
}

/** The sections in the order the tablist draws them. */
export const PANEL_TABS: PanelTab[] = ['changes', 'tasks', 'agents', 'jobs', 'review']

/** The id of each tab, so its body can name it with `aria-labelledby`. */
export const PANEL_TAB_IDS: Record<PanelTab, string> = {
  changes: 'sp-t-changes',
  tasks: 'sp-t-tasks',
  agents: 'sp-t-agents',
  jobs: 'sp-t-jobs',
  review: 'sp-t-review',
}

/** The id of each body, so its tab can point at it with `aria-controls`. */
export const PANEL_BODY_IDS: Record<PanelTab, string> = {
  changes: 'sp-p-changes',
  tasks: 'sp-p-tasks',
  agents: 'sp-p-agents',
  jobs: 'sp-p-jobs',
  review: 'sp-p-review',
}

/** The glyph each section wears, from the artboard's own symbols. */
export const PANEL_TAB_ICONS: Record<PanelTab, IconName> = {
  changes: 'file',
  tasks: 'list-checks',
  agents: 'clock',
  jobs: 'cog',
  review: 'shield',
}

/**
 * The tab a horizontal or vertical move asks for: the arrow keys walk the list
 * and wrap, Home and End jump to the ends. `null` for every other key, which
 * keeps its own meaning.
 */
export function panelTabAfter(key: string, from: PanelTab): PanelTab | null {
  const index = PANEL_TABS.indexOf(from)
  switch (key) {
    case 'ArrowRight':
    case 'ArrowDown':
      return PANEL_TABS[(index + 1) % PANEL_TABS.length]
    case 'ArrowLeft':
    case 'ArrowUp':
      return PANEL_TABS[(index - 1 + PANEL_TABS.length) % PANEL_TABS.length]
    case 'Home':
      return PANEL_TABS[0]
    case 'End':
      return PANEL_TABS[PANEL_TABS.length - 1]
    default:
      return null
  }
}

// The pure rules of the multi-tab file drawer (file-drawer-tabs T1): opening
// dedupes by path and focuses it, selecting keeps the order, and closing the
// active tab lands on its next neighbour (or the previous one).
export type DrawerTab = { path: string; line: number | null }

export type TabModel = { tabs: DrawerTab[]; active: string | null }

/** Opens or focuses `path`, replacing its target line and keeping the order. */
export function openFileTab(
  model: TabModel,
  path: string,
  line: number | null = null,
): TabModel {
  const index = model.tabs.findIndex((tab) => tab.path === path)
  if (index >= 0) {
    const tabs = model.tabs.map((tab, at) => (at === index ? { path, line } : tab))
    return { tabs, active: path }
  }
  return { tabs: [...model.tabs, { path, line }], active: path }
}

/** Focuses an open tab; an unknown path changes nothing. */
export function selectFileTab(model: TabModel, path: string): TabModel {
  if (!model.tabs.some((tab) => tab.path === path)) return model
  return { tabs: model.tabs, active: path }
}

/** Closes one tab, choosing the neighbour when the active one goes. */
export function closeFileTab(
  model: TabModel,
  path: string,
): { model: TabModel; closedActive: boolean } {
  const index = model.tabs.findIndex((tab) => tab.path === path)
  if (index < 0) return { model, closedActive: false }
  const tabs = model.tabs.filter((tab) => tab.path !== path)
  if (model.active !== path) return { model: { tabs, active: model.active }, closedActive: false }
  if (tabs.length === 0) return { model: { tabs, active: null }, closedActive: true }
  const next = tabs[index] ?? tabs[tabs.length - 1]
  return { model: { tabs, active: next.path }, closedActive: true }
}

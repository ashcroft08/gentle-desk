// The app's composer catalog, as the new-chat sheet reads it (pwa-parity S6):
// the models and thinking levels the app's foreground chip knows, validated off
// the wire before any of them is offered.

export type CatalogModel = { provider: string; model_id: string; name: string }

export type Catalog = {
  model: CatalogModel | null
  thinking_level: string | null
  thinking_levels: string[]
  models: CatalogModel[]
}

/** The option value of one model: provider and id, which the action sends. */
export function modelKey(model: CatalogModel): string {
  return `${model.provider}/${model.model_id}`
}

function modelOf(value: unknown): CatalogModel | null {
  if (value === null || typeof value !== 'object') return null
  const row = value as { provider?: unknown; model_id?: unknown; name?: unknown }
  if (typeof row.provider !== 'string' || row.provider.trim() === '') return null
  if (typeof row.model_id !== 'string' || row.model_id.trim() === '') return null
  if (typeof row.name !== 'string' || row.name.trim() === '') return null
  return { provider: row.provider, model_id: row.model_id, name: row.name }
}

/** The catalog `GET api/composer` answers, or `null` when it is not that shape. */
export function catalogOf(value: unknown): Catalog | null {
  if (value === null || typeof value !== 'object') return null
  const view = value as {
    model?: unknown
    thinking_level?: unknown
    thinking_levels?: unknown
    models?: unknown
  }
  if (!Array.isArray(view.models) || !Array.isArray(view.thinking_levels)) return null
  const models: CatalogModel[] = []
  for (const raw of view.models) {
    const model = modelOf(raw)
    if (model === null) return null
    models.push(model)
  }
  const levels: string[] = []
  for (const raw of view.thinking_levels) {
    if (typeof raw !== 'string' || raw.trim() === '') return null
    levels.push(raw)
  }
  const current = view.model === null || view.model === undefined ? null : modelOf(view.model)
  return {
    model: current,
    thinking_level: typeof view.thinking_level === 'string' ? view.thinking_level : null,
    thinking_levels: levels,
    models,
  }
}

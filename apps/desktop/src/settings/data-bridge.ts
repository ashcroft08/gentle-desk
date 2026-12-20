// The Data and backup pane's three calls (settings-improvements T1/T2): open the
// config folder, export the non-secret preferences, and import the same
// document. They live together because one section uses them and they share one
// answer shape - a refusal carries the reason the pane draws.
import { commands, type ViewState_Serialize as ViewState } from '../contract/bindings'

/** Opens the app config folder in the OS file manager. */
export async function openConfigFolder(): Promise<{ ok: true } | { ok: false; error: string }> {
  try {
    const answer = await commands.openConfigFolder()
    if (answer.status === 'ok') return { ok: true }
    return { ok: false, error: answer.error }
  } catch (error) {
    return { ok: false, error: error instanceof Error ? error.message : String(error) }
  }
}

/** Exports this run's non-secret preferences as pretty JSON. */
export async function exportSettings(): Promise<
  { ok: true; json: string } | { ok: false; error: string }
> {
  try {
    const answer = await commands.exportSettings()
    if (answer.status === 'ok') return { ok: true, json: answer.data }
    return { ok: false, error: answer.error }
  } catch (error) {
    return { ok: false, error: error instanceof Error ? error.message : String(error) }
  }
}

/** Imports a settings document, replacing only the safe preferences. */
export async function importSettings(
  json: string,
): Promise<{ ok: true; view: ViewState } | { ok: false; error: string }> {
  try {
    const answer = await commands.importSettings(json)
    if (answer.status === 'ok') return { ok: true, view: answer.data }
    return { ok: false, error: answer.error }
  } catch (error) {
    return { ok: false, error: error instanceof Error ? error.message : String(error) }
  }
}

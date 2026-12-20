// The workspace file commands the Cambios explorer and the file drawer call
// (changes-tree-viewer T1/T3; file-preview-editor T1/T3): one thin layer over
// the generated contract, turning a typed refusal into a value the page can
// word itself.
import { commands, type WorkspaceFileView, type WorkspaceMediaView, type WorkspaceTreeView, type WorkspaceWriteView } from '../contract/bindings'

/** One workspace file index: `null` when the folder could not be read, so the
 * tab shows its own words. */
export async function workspaceTree(folder: string): Promise<WorkspaceTreeView | null> {
  try {
    const answer = await commands.workspaceTree(folder)
    return answer.status === 'ok' ? answer.data : null
  } catch {
    return null
  }
}

/** One previewable binary document (PDF or image) from the workspace. */
export type WorkspaceMediaResult =
  | { ok: true; media: WorkspaceMediaView }
  | { ok: false; reason: string }

export async function workspaceMedia(folder: string, path: string): Promise<WorkspaceMediaResult> {
  try {
    const answer = await commands.workspaceMedia(folder, path)
    return answer.status === 'ok' ? { ok: true, media: answer.data } : { ok: false, reason: answer.error }
  } catch (error) {
    return { ok: false, reason: typeof error === 'string' ? error : error instanceof Error ? error.message : String(error) }
  }
}

/** What one workspace file read answered: the bounded text or the shell's reason. */
export type WorkspaceFileResult =
  | { ok: true; file: WorkspaceFileView }
  | { ok: false; reason: string }

/** One file for the preview drawer. A refusal carries the reason the page words
 * itself; nothing is thrown back at the view. */
export async function workspaceFile(folder: string, path: string): Promise<WorkspaceFileResult> {
  try {
    const answer = await commands.workspaceFile(folder, path)
    return answer.status === 'ok' ? { ok: true, file: answer.data } : { ok: false, reason: answer.error }
  } catch (error) {
    return { ok: false, reason: typeof error === 'string' ? error : error instanceof Error ? error.message : String(error) }
  }
}

/** What one workspace save answered: the bytes written or the shell's reason. */
export type WorkspaceWriteResult =
  | { ok: true; saved: WorkspaceWriteView }
  | { ok: false; reason: string }

/** Saves the editor drawer's text over one existing workspace file. The shell
 * validates containment, binary target and size. */
export async function workspaceWriteFile(
  folder: string,
  path: string,
  content: string,
): Promise<WorkspaceWriteResult> {
  try {
    const answer = await commands.workspaceWriteFile(folder, path, content)
    return answer.status === 'ok' ? { ok: true, saved: answer.data } : { ok: false, reason: answer.error }
  } catch (error) {
    return { ok: false, reason: typeof error === 'string' ? error : error instanceof Error ? error.message : String(error) }
  }
}

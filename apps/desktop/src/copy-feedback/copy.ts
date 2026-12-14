// What a copy button says while it says it (maintainer: «puedes poner un mensaje
// de copiado en el portapapeles o copiado algo asi para avisar al usuario que se
// copio uno de los enlaces, lo mismo en el chat cuando se copia una respuesta»):
// one word for a copy that landed and one line for a copy that did not, in both
// languages, plus the ONE place the page itself talks to the system clipboard.
//
// Why the page writes the clipboard at all: no intent can answer for it.
// `UiIntent::CopyText` reaches `clipboard::copy_off_thread`
// (apps/desktop/src-tauri/src/commands.rs:679), which spawns a thread of its own
// and only LOGS a refused write - the command answers the pushed view, never the
// result. `UiIntent::CopyMessage` does the same through `Command::CopyToClipboard`
// (crates/app/src/chats/intents.rs:399). The webview's own
// `navigator.clipboard.writeText` - the seam the sidebar's "Copy file path"
// already uses (apps/desktop/src/sidebar/ChatRow.svelte:129) - resolves or rejects,
// so it is the path a button that must not lie can use.
//
// The strings are the same ones the intents carry, never a re-composition: the
// phone buttons hand over `PhoneView.command`/`PhoneView.address` exactly as the
// shell derived them, and a reply hands over `MessageView.text`, which is the very
// `message.text` the CopyMessage intent copies (apps/desktop/src-tauri/src/view.rs:139).
import type { LanguageView } from '../contract/bindings'

/** How long the word stays on the button before it returns (about 1.5 s). */
export const COPY_FEEDBACK_MS = 1500

/** What a copy button says, in one language. */
export interface CopyFeedbackCopy {
  /** The word a copy that landed leaves in place, and what a reader hears. */
  copied: string
  /** The same for a copy the system refused. */
  failed: string
}

/** English. */
const ENGLISH: CopyFeedbackCopy = {
  copied: 'Copied',
  failed: "Couldn't copy",
}

/** Neutral Spanish, the app's house register. */
const SPANISH: typeof ENGLISH = {
  copied: 'Copiado',
  failed: 'No se pudo copiar',
}

/** The copy feedback's words in `language`, the whole dictionary at once (D4). */
export function copyFeedbackCopy(language: LanguageView): CopyFeedbackCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

/**
 * Puts `text` on the system clipboard and answers whether it really got there: a
 * write that resolved is `true`, a refused write and a surface with no clipboard
 * API at all are `false`. Nothing is thrown at the caller - the button's word is
 * the only thing this result decides.
 */
export async function copyToClipboard(text: string): Promise<boolean> {
  const clipboard = typeof navigator === 'undefined' ? undefined : navigator.clipboard
  if (typeof clipboard?.writeText !== 'function') return false
  try {
    await clipboard.writeText(text)
    return true
  } catch {
    return false
  }
}

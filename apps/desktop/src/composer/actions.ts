// The composer's event actions (attach, paste, send, queued edit, image take,
// typing and key chords), split out of Composer.svelte so the component stays
// within its line budget. Each action reads the composer's live values through
// the host getters, so a prop or derived slice always answers the current frame.
import { dispatchIntent, pasteImage, removeImage } from '../bridge'
import type { ImageView } from '../contract/bindings'
import { attachPaths, emptyDraft, withoutPath, type AttachmentDraft } from './attachment-draft'
import { promptWithPaths } from './attach'
import type { ComposerCopy } from './copy'
import type { ImageMarkerController } from './image-markers'
import { shouldSend } from './keys'
import { clipboardHasImage } from './paste'

type DraftStore = {
  setText(chat: string, value: string): void
  setChips(chatId: string, next: AttachmentDraft): void
}

export type ComposerActionsHost = {
  chat(): string | null
  text(): string
  draft(): AttachmentDraft
  sendable(): boolean
  stopMode(): boolean
  folderPath(): string | null
  copy(): ComposerCopy
  box(): HTMLTextAreaElement | null
  images(): ImageView[]
  dictationTyped(): void
  store: DraftStore
  markers: ImageMarkerController
}

export function createComposerActions(host: ComposerActionsHost) {
  /** The clip and the drop both land here (T4, S3, R6): Rust says what each
   * path is, an image keeps the road it already had, every other file becomes a
   * chip, and a refused path draws ONE line instead. A picker or drop that
   * arrives after the chat changed attaches nothing: the chips belong to the
   * message of the chat they were chosen for. */
  async function attach(paths: string[]): Promise<void> {
    const chat = host.chat()
    if (chat === null || paths.length === 0) return
    const chosenFor = chat
    host.markers.capture()
    const next = await attachPaths(
      host.draft(),
      chat,
      paths,
      host.folderPath(),
      host.copy().attachFailed,
    )
    if (host.chat() !== chosenFor || next === null) return
    host.store.setChips(chosenFor, next)
  }

  /**
   * The image the clipboard holds, pasted into this message (paste-screenshot T2,
   * S1, S3, S5): Rust reads the bitmap and answers the slice, exactly as a drop
   * does. A browser copy carries an image AND text/html + a URL; the image wins,
   * so that paste is taken from the box and the HTML/URL text is never pasted
   * beside it. A clipboard holding only TEXT is the box's own paste and typing it
   * reads as it always did - the default is never prevented without an image.
   */
  function pasted(event: ClipboardEvent): void {
    if (host.chat() === null) return
    host.markers.capture()
    if (clipboardHasImage(event.clipboardData)) event.preventDefault()
    void pasteImage()
  }

  /** Takes one chip away before the send. Nothing is sent and nothing is read;
   * a file outside the chat's folder is attached like any other (R5). */
  function remove(path: string): void {
    const chat = host.chat()
    if (chat !== null) host.store.setChips(chat, withoutPath(host.draft(), path))
  }

  /**
   * Sends the trimmed draft with the chips' whole paths below it, one per line
   * (T4, S3, R6), and clears both. A message with no text and only files is a
   * send like any other; the chips are cleared once it is dispatched, never on
   * an attach.
   */
  function send(): void {
    const chat = host.chat()
    if (!host.sendable() || chat === null) return
    const value = promptWithPaths(
      host.text(),
      host.draft().attached.map((view) => view.path),
    )
    if (value === '') return
    host.store.setText(chat, '')
    host.store.setChips(chat, emptyDraft())
    void dispatchIntent({ type: 'SendPrompt', data: { text: value } })
    host.box()?.focus()
  }

  /** Takes one waiting prompt back into the draft (composer-queued-redesign S2):
   * its text returns to the box and Rust gives its attached images back, so the
   * `[img#N]` markers in the restored text keep naming the same images. */
  function editQueued(item: { id: number; text: string }): void {
    const chat = host.chat()
    if (chat === null) return
    host.store.setText(chat, item.text)
    host.store.setChips(chat, emptyDraft())
    void dispatchIntent({ type: 'TakeQueuedPrompt', data: { chat_id: chat, id: item.id } })
    host.box()?.focus()
  }

  /** Takes one attached image away. Nothing is sent; Rust answers the slice.
   * Its `[img#N]` marker leaves the draft and the later markers renumber (S1). */
  function take(id: string): void {
    host.markers.take(host.chat(), host.images(), id)
    void removeImage(id)
  }

  function typed(event: Event): void {
    const chat = host.chat()
    if (chat === null) return
    // The note of the last dictation belongs to the moment it landed: the first
    // key typed after it says the person read it and moved on.
    host.dictationTyped()
    const value = (event.currentTarget as HTMLTextAreaElement).value
    // An image marker is atomic: erasing or editing part of `[img#N]` takes the
    // whole marker and detaches image N (S1 follow-up).
    const edited = host.markers.edited(chat, host.images(), value)
    host.store.setText(chat, edited.text)
    for (const id of edited.removedIds) void removeImage(id)
  }

  function keyed(event: KeyboardEvent): void {
    // Escape stops a running turn, the same Abort the Stop button sends; with
    // nothing running it keeps the meaning the box gives it.
    if (event.key === 'Escape' && host.stopMode()) {
      event.preventDefault()
      void dispatchIntent({ type: 'Abort' })
      return
    }
    // Only a send takes the Enter: with nothing to send, or a chat that cannot
    // take a prompt, the key keeps the meaning the box gives it.
    if (!shouldSend(event) || !host.sendable()) return
    event.preventDefault()
    send()
  }

  function submitted(event: SubmitEvent): void {
    event.preventDefault()
    send()
  }

  return { attach, pasted, remove, editQueued, take, typed, keyed, submitted }
}

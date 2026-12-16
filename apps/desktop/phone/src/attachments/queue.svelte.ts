// The composer's pending attachments (phone-attachments T4, S1, S2, S7;
// phone-polish T5, T6): one list for images and documents, at most 8 together,
// each uploaded as soon as it is picked and a chat exists. Validation happens
// before anything leaves the phone; a refused item stays in the strip until the
// user removes it, and Send waits for every upload to finish and for no refused
// item to remain. Images carry an object URL preview of their downscaled JPEG,
// revoked when the row is removed and when the owner unmounts (dispose).

import { downscaleImage, jpegName } from './downscale'
import { previewUrlOf, revokePreview } from './preview'
import { documentProblem, MAX_ATTACHMENTS } from './rules'
import type { AttachmentKind, AttachmentProblem } from './rules'
import type { AttachmentHost, AttachmentItem, DraftPayload } from './types'
import { blobToBase64, removeAttachment, uploadAttachment } from './upload'

export type {
  AttachmentHost,
  AttachmentItem,
  AttachmentStatus,
  DraftPayload,
} from './types'

const clamp = (value: number): number => Math.max(0, Math.min(100, Math.round(value)))

export function createAttachments(host: AttachmentHost) {
  const deferred = host.deferred === true
  const uploadFn = host.upload ?? uploadAttachment
  const removeFn = host.remove ?? removeAttachment
  let items = $state<AttachmentItem[]>([])
  let countNotice = $state(false)
  let nextKey = 1
  const blobs = new Map<number, Blob>()

  const uploading = $derived(items.filter((item) => item.status === 'uploading').length)
  const blocked = $derived(items.some((item) => item.status === 'refused' || item.status === 'failed'))
  const ready = $derived(uploading === 0 && !blocked)
  const badItem = $derived(
    items.find((item) => item.status === 'refused' || item.status === 'failed'),
  )
  const warning = $derived.by<AttachmentProblem | null>(() => {
    if (badItem?.problem) return badItem.problem
    if (countNotice && items.length >= MAX_ATTACHMENTS) return 'count'
    return null
  })
  const warningName = $derived(badItem?.problem ? badItem.name : '')

  function makeItem(kind: AttachmentKind, name: string, size: number, chat: string): AttachmentItem {
    return {
      key: nextKey++,
      kind,
      name,
      size,
      status: 'uploading',
      progress: 0,
      problem: null,
      serverId: null,
      chat,
      previewUrl: null,
    }
  }

  function patch(key: number, change: Partial<AttachmentItem>): void {
    items = items.map((item) => (item.key === key ? { ...item, ...change } : item))
  }

  async function push(
    key: number,
    chat: string,
    kind: AttachmentKind,
    name: string,
    blob: Blob,
  ): Promise<void> {
    const result = await uploadFn({ chat, kind, name, blob }, (percent) => {
      patch(key, { progress: clamp(percent) })
    })
    const stillThere = items.some((item) => item.key === key)
    if (result.ok) {
      if (stillThere) {
        patch(key, { status: 'done', progress: 100, serverId: result.id })
      } else {
        // The user removed the row while it was on the wire: clean the server side.
        void removeFn(chat, result.id)
      }
      return
    }
    if (stillThere) {
      const failed = result.failure === 'upload' || result.failure === 'network'
      patch(key, { status: failed ? 'failed' : 'refused', problem: result.failure })
    }
  }

  async function prepareImage(item: AttachmentItem, file: File): Promise<void> {
    let blob: Blob
    try {
      blob = await downscaleImage(file)
    } catch {
      if (items.some((entry) => entry.key === item.key)) {
        patch(item.key, { status: 'refused', problem: 'decode' })
      }
      return
    }
    const name = jpegName(file.name)
    const stillThere = items.some((entry) => entry.key === item.key)
    if (stillThere) {
      patch(item.key, { name, size: blob.size, previewUrl: previewUrlOf(blob) })
    }
    if (deferred || item.chat === '') {
      if (stillThere) {
        blobs.set(item.key, blob)
        patch(item.key, { status: 'done', progress: 100 })
      }
      return
    }
    await push(item.key, item.chat, 'image', name, blob)
  }

  /** Validates and adds the picked files: refusals stay in the strip, valid ones upload now. */
  function add(kind: AttachmentKind, files: File[]): void {
    countNotice = false
    const chat = deferred ? '' : (host.chat?.() ?? '')
    for (const file of files) {
      if (items.length >= MAX_ATTACHMENTS) {
        countNotice = true
        break
      }
      if (kind === 'document') {
        const problem = documentProblem(file)
        const item = makeItem('document', file.name, file.size, chat)
        if (problem !== null) {
          items = [...items, { ...item, status: 'refused', problem }]
          continue
        }
        if (deferred || chat === '') {
          blobs.set(item.key, file)
          items = [...items, { ...item, status: 'done', progress: 100 }]
          continue
        }
        items = [...items, item]
        void push(item.key, chat, 'document', file.name, file)
        continue
      }
      // Decoding the bytes is the proof, not the declared MIME: Android's gallery
      // hands back `application/octet-stream` or nothing for a valid photo.
      const item = makeItem('image', file.name, file.size, chat)
      items = [...items, item]
      void prepareImage(item, file)
    }
  }

  /** Drops one row and, when the server had already stored it, asks it back off. */
  function remove(item: AttachmentItem): void {
    revokePreview(items.find((entry) => entry.key === item.key)?.previewUrl ?? item.previewUrl)
    items = items.filter((entry) => entry.key !== item.key)
    blobs.delete(item.key)
    if (!deferred && item.serverId !== null) void removeFn(item.chat, item.serverId)
  }

  /** Empties the strip after a send the server accepted (or a fresh start). */
  function clear(): void {
    for (const item of items) revokePreview(item.previewUrl)
    items = []
    countNotice = false
    blobs.clear()
  }

  /** Revokes every preview when the owning composer unmounts. */
  function dispose(): void {
    clear()
  }

  /**
   * Uploads every locally held item to the chat `continue` just opened, through
   * the same validated upload path the chat composer uses. Answers whether every
   * item is done and none failed.
   */
  async function flush(chat: string): Promise<boolean> {
    const held = items.filter((item) => item.chat === '' && item.status === 'done')
    let ok = true
    for (const item of held) {
      const blob = blobs.get(item.key)
      if (blob === undefined) {
        ok = false
        continue
      }
      patch(item.key, { chat, status: 'uploading', progress: 0 })
      await push(item.key, chat, item.kind, item.name, blob)
      if (items.some((entry) => entry.key === item.key && entry.status === 'done')) {
        blobs.delete(item.key)
      } else {
        ok = false
      }
    }
    return ok && items.every((item) => item.status === 'done')
  }

  /**
   * The prepared items as base64 payloads for `/api/new`, in list order. `null`
   * when any prepared bytes could not be read (the caller words a refusal).
   */
  async function payloads(): Promise<DraftPayload[] | null> {
    const readyItems = items.filter((item) => item.status === 'done')
    const out: DraftPayload[] = []
    for (const item of readyItems) {
      const blob = blobs.get(item.key)
      if (blob === undefined) return null
      try {
        out.push({ kind: item.kind, name: item.name, data: await blobToBase64(blob) })
      } catch {
        return null
      }
    }
    return out
  }

  return {
    get items() {
      return items
    },
    get uploading() {
      return uploading
    },
    get ready() {
      return ready
    },
    get warning() {
      return warning
    },
    get warningName() {
      return warningName
    },
    add,
    remove,
    clear,
    dispose,
    flush,
    payloads,
  }
}

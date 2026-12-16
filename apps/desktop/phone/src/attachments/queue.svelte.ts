// The composer's pending attachments (phone-attachments T4, S1, S2, S7): one
// list for images and documents, at most 8 together, each uploaded as soon as it
// is picked. Validation happens before anything leaves the phone; a refused item
// stays in the strip until the user removes it, and Send waits for every upload
// to finish and for no refused item to remain.

import { downscaleImage, jpegName } from './downscale'
import {
  documentProblem,
  MAX_ATTACHMENTS,
  type AttachmentKind,
  type AttachmentProblem,
} from './rules'
import {
  blobToBase64,
  removeAttachment,
  uploadAttachment,
  type RemoveFn,
  type UploadFn,
} from './upload'

export type AttachmentStatus = 'uploading' | 'done' | 'refused' | 'failed'

/** One row in the strip, with its own upload progress. */
export interface AttachmentItem {
  key: number
  kind: AttachmentKind
  name: string
  size: number
  status: AttachmentStatus
  progress: number
  problem: AttachmentProblem | null
  serverId: string | null
  chat: string
}

export interface AttachmentHost {
  /** The chat this dock sends to: read when a file is picked. Omitted for a draft queue. */
  chat?: () => string
  upload?: UploadFn
  remove?: RemoveFn
  /**
   * When true (the new-chat sheet): validate and prepare locally, hold the bytes
   * here, and never call `api/upload` - the caller sends them on `/api/new`
   * through [`payloads`](ReturnType<typeof createAttachments>['payloads']).
   */
  deferred?: boolean
}

/** One prepared attachment ready to ride on a new-chat request. */
export interface DraftPayload {
  kind: AttachmentKind
  name: string
  data: string
}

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
    patch(item.key, { name, size: blob.size })
    if (deferred) {
      if (items.some((entry) => entry.key === item.key)) {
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
        if (deferred) {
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
    items = items.filter((entry) => entry.key !== item.key)
    blobs.delete(item.key)
    if (!deferred && item.serverId !== null) void removeFn(item.chat, item.serverId)
  }

  /** Empties the strip after a send the server accepted (or a fresh start). */
  function clear(): void {
    items = []
    countNotice = false
    blobs.clear()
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
    payloads,
  }
}

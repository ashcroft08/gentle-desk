// The attachment queue's public shapes (phone-attachments T4; phone-polish T6).

import type { AttachmentKind, AttachmentProblem } from './rules'
import type { RemoveFn, UploadFn } from './upload'

export type AttachmentStatus = 'uploading' | 'done' | 'refused' | 'failed'

/** One row in the strip, with its own upload progress and image preview URL. */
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
  /** Object URL of the downscaled JPEG for an image, `null` for documents. */
  previewUrl: string | null
}

export interface AttachmentHost {
  /**
   * The chat this dock sends to: read when a file is picked. Empty (or omitted)
   * holds the prepared bytes locally until `flush` names the chat - what the
   * resume flow does before `continue` answered one. Omitted with `deferred` is
   * the new-chat draft queue.
   */
  chat?: () => string
  upload?: UploadFn
  remove?: RemoveFn
  /**
   * When true (the new-chat sheet): validate and prepare locally, hold the bytes
   * here, and never call `api/upload` - the caller sends them on `/api/new`
   * through `payloads`.
   */
  deferred?: boolean
}

/** One prepared attachment ready to ride on a new-chat request. */
export interface DraftPayload {
  kind: AttachmentKind
  name: string
  data: string
}

// The phone's upload client (phone-attachments T4, S3-S5): one item per POST to
// `api/upload` as base64 JSON, with its own progress, and `api/upload/remove` to
// take a pending item back off a chat. Both URLs are relative like every other
// endpoint of this build (`api.ts`).

import { UPLOAD_REMOVE_URL, UPLOAD_URL } from '../api'
import { apiFetch, apiRequest, finishRequest } from '../request'
import type { AttachmentKind, AttachmentProblem } from './rules'

/** One attachment to upload: the chat, its kind, its display name and its bytes. */
export interface UploadTask {
  chat: string
  kind: AttachmentKind
  name: string
  blob: Blob
}

/** What one upload answered: the server's pending id, or the typed warning. */
export type UploadResult =
  | { ok: true; id: string }
  | { ok: false; failure: AttachmentProblem; status: number | null }

/** Runs one upload, reporting 0..100 while the bytes travel. */
export type UploadFn = (task: UploadTask, onProgress: (percent: number) => void) => Promise<UploadResult>

/** Takes one pending attachment off a chat; never throws. */
export type RemoveFn = (chat: string, id: string) => Promise<boolean>

/** Standard base64 of `bytes`, chunked so a large document cannot blow the call stack. */
export function encodeBase64(bytes: Uint8Array): string {
  let binary = ''
  const chunk = 0x8000
  for (let offset = 0; offset < bytes.length; offset += chunk) {
    const slice = bytes.subarray(offset, offset + chunk)
    let part = ''
    for (const byte of slice) part += String.fromCharCode(byte)
    binary += part
  }
  return btoa(binary)
}

/** A Blob's bytes as strict base64, without any data-URL prefix. */
export async function blobToBase64(blob: Blob): Promise<string> {
  let buffer: ArrayBuffer
  if (typeof blob.arrayBuffer === 'function') {
    buffer = await blob.arrayBuffer()
  } else {
    buffer = await new Promise<ArrayBuffer>((resolve, reject) => {
      const reader = new FileReader()
      reader.onload = () => resolve(reader.result as ArrayBuffer)
      reader.onerror = () => reject(reader.error ?? new Error('blob could not be read'))
      reader.readAsArrayBuffer(blob)
    })
  }
  return encodeBase64(new Uint8Array(buffer))
}

/** The client warning one refused upload status maps to. */
export function uploadFailureOf(status: number): AttachmentProblem {
  if (status === 409) return 'count'
  if (status === 413) return 'size'
  return 'upload'
}

/**
 * Uploads one attachment through `XMLHttpRequest`: unlike `fetch`, it reports
 * the bytes as they are sent, which is what each strip row's progress bar shows.
 */
export const uploadAttachment: UploadFn = async (task, onProgress) => {
  let data: string
  try {
    data = await blobToBase64(task.blob)
  } catch {
    return { ok: false, failure: 'upload', status: null }
  }
  const request = apiRequest(UPLOAD_URL)
  return new Promise<UploadResult>((resolve) => {
    const xhr = new XMLHttpRequest()
    xhr.open('POST', request.url)
    xhr.setRequestHeader('Content-Type', 'application/json')
    xhr.upload.onprogress = (event) => {
      if (!event.lengthComputable || event.total <= 0) return
      onProgress(Math.max(0, Math.min(100, Math.round((event.loaded / event.total) * 100))))
    }
    xhr.onerror = () => resolve({ ok: false, failure: 'network', status: null })
    xhr.onabort = () => resolve({ ok: false, failure: 'upload', status: null })
    xhr.onload = () => {
      finishRequest(request.machine, xhr.status)
      if (xhr.status < 200 || xhr.status >= 300) {
        resolve({ ok: false, failure: uploadFailureOf(xhr.status), status: xhr.status })
        return
      }
      try {
        const parsed: unknown = JSON.parse(xhr.responseText)
        const id =
          parsed !== null && typeof parsed === 'object'
            ? (parsed as { id?: unknown }).id
            : undefined
        if (typeof id === 'string' && id !== '') {
          resolve({ ok: true, id })
          return
        }
      } catch {
        // Falls through to the typed refusal: no id means nothing was proven done.
      }
      resolve({ ok: false, failure: 'upload', status: xhr.status })
    }
    xhr.send(JSON.stringify({ chat: task.chat, kind: task.kind, name: task.name, data }))
  })
}

/** Takes one pending attachment off the chat on the server; never throws. */
export const removeAttachment: RemoveFn = async (chat, id) => {
  try {
    const response = await apiFetch(UPLOAD_REMOVE_URL, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ chat, id }),
    })
    return response.ok
  } catch {
    return false
  }
}

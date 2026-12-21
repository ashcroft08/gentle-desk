// The attachment limits the phone checks before it sends anything
// (phone-attachments T4, L7; pwa-parity S8): 8 attachments per message,
// documents up to the desktop's own 64 MiB cap of the seven whitelisted
// extensions. The server validates every byte again; these rules keep an
// impossible file from ever leaving the phone.

/** How many pending attachments one message may carry, images and documents together. */
export const MAX_ATTACHMENTS = 8

/** The largest document the phone will try to upload: 64 MiB (desktop cap, S8). */
export const MAX_DOCUMENT_BYTES = 64 * 1024 * 1024

/** The document extensions the server accepts, lower-case. */
export const DOCUMENT_EXTENSIONS = ['pdf', 'txt', 'md', 'csv', 'json', 'docx', 'xlsx'] as const

/** What one attachment is, as the upload route names it. */
export type AttachmentKind = 'image' | 'document'

/** Why an attachment cannot be sent, as the copy module words it. */
export type AttachmentProblem = 'type' | 'size' | 'count' | 'upload' | 'network' | 'decode'

/** A file's lower-case extension, taken from its last path segment; `null` when it has none. */
export function documentExtension(name: string): string | null {
  const base = name.split(/[\\/]/).pop() ?? name
  const dot = base.lastIndexOf('.')
  if (dot < 0 || dot === base.length - 1) return null
  return base.slice(dot + 1).toLowerCase()
}

/** Whether a document's name carries one of the whitelisted extensions. */
export function isAllowedDocument(name: string): boolean {
  const extension = documentExtension(name)
  if (extension === null) return false
  return (DOCUMENT_EXTENSIONS as readonly string[]).includes(extension)
}

/** The first client-side refusal for a document, or `null` when it may upload. */
export function documentProblem(file: { name: string; size: number }): 'type' | 'size' | null {
  if (!isAllowedDocument(file.name)) return 'type'
  if (file.size > MAX_DOCUMENT_BYTES) return 'size'
  return null
}

/** A document's size for the strip row: `420 KB`, `64 MB`, `512 B`. */
export function formatBytes(bytes: number): string {
  if (bytes >= 1024 * 1024) {
    const mb = bytes / (1024 * 1024)
    return `${Number.isInteger(mb) ? mb : mb.toFixed(1)} MB`
  }
  if (bytes >= 1024) return `${Math.round(bytes / 1024)} KB`
  return `${Math.max(0, Math.round(bytes))} B`
}

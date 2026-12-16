// The image preview URL of the attachment strip (phone-polish T6, S9): one object
// URL per downscaled JPEG, revoked on remove and on owner unmount.

export function previewUrlOf(blob: Blob): string | null {
  if (typeof URL === 'undefined' || typeof URL.createObjectURL !== 'function') return null
  return URL.createObjectURL(blob)
}

export function revokePreview(url: string | null): void {
  if (url !== null && typeof URL !== 'undefined' && typeof URL.revokeObjectURL === 'function') {
    URL.revokeObjectURL(url)
  }
}

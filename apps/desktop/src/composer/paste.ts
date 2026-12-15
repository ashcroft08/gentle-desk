// The composer's paste rule at the clipboard boundary (paste-screenshot T3, S5).
//
// A browser's "Copy image" puts the image AND text/html + a URL on the
// clipboard. When an image is there, the image wins: the composer takes the
// paste and asks the shell for the bitmap, so the browser's HTML/URL text is
// never pasted beside it. A clipboard with only text or HTML (no image) is
// untouched: the box's own paste stays exactly what it always was (S3).

/** Whether a clipboard paste carries an image (a screenshot, or a browser copy). */
export function clipboardHasImage(data: DataTransfer | null | undefined): boolean {
  if (data === null || data === undefined) return false
  const items = Array.from(data.items ?? [])
  if (items.some((item) => item.kind === 'file' && item.type.startsWith('image/'))) {
    return true
  }
  return Array.from(data.files ?? []).some((file) => file.type.startsWith('image/'))
}

// The drawer's markdown link listener: relative workspace links (with an
// optional `:line` suffix) open in the file drawer instead of navigating the
// webview, while external links stay untouched.
import { linkTargetOf } from './file-target'

export function attachFileLinkListener(
  host: HTMLElement,
  folder: string,
  open: (path: string, line?: number) => void,
): () => void {
  const onClick = (event: MouseEvent) => {
    if (event.type === 'auxclick' && event.button !== 1) return
    const target = event.target
    const anchor = target instanceof Element ? target.closest('a') : null
    if (anchor === null) return
    const link = linkTargetOf(anchor.getAttribute('href'), folder)
    if (link === null) return
    event.preventDefault()
    event.stopPropagation()
    open(link.path, link.line)
  }
  host.addEventListener('click', onClick, true)
  host.addEventListener('auxclick', onClick, true)
  return () => {
    host.removeEventListener('click', onClick, true)
    host.removeEventListener('auxclick', onClick, true)
  }
}

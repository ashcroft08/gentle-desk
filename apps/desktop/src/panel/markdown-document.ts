// Pure helpers of the markdown document preview (file-preview-editor T5): where
// a document's image points inside the workspace, and the async pass that swaps
// local pictures for their tokenized gentle-media urls while any image that
// cannot be served locally (remote, data-less, escaping the folder) falls back
// to its alt text, so a preview never reaches the network.

/** What one image src resolves to inside a workspace document. */
export type DocImage =
  | { kind: 'local'; path: string }
  | { kind: 'data' }
  | { kind: 'alt' }

/** Loads the media url of one workspace-relative image, or `null` when it
 * cannot be previewed (missing, unsupported, refused by the shell). */
export type ImageLoader = (relativePath: string) => Promise<string | null>

function directoryOf(filePath: string): string[] {
  const parts = filePath.split('/')
  parts.pop()
  return parts.filter((part) => part !== '' && part !== '.')
}

/** Resolves `src` against the markdown file's directory, staying inside the
 * workspace: `data:` images stay, remote or scheme urls become alt text. */
export function resolveDocImage(filePath: string, src: string): DocImage {
  const raw = src.trim()
  if (raw === '') return { kind: 'alt' }
  if (/^data:image\//i.test(raw)) return { kind: 'data' }
  if (/^[a-z][a-z0-9+.-]*:/i.test(raw) || raw.startsWith('//')) return { kind: 'alt' }
  const clean = raw.split(/[?#]/)[0]
  let decoded: string
  try {
    decoded = decodeURIComponent(clean)
  } catch {
    decoded = clean
  }
  const segments = decoded.startsWith('/') ? [] : directoryOf(filePath)
  for (const part of decoded.replace(/\\/g, '/').split('/')) {
    if (part === '' || part === '.') continue
    if (part === '..') {
      if (segments.length === 0) return { kind: 'alt' }
      segments.pop()
      continue
    }
    segments.push(part)
  }
  if (segments.length === 0) return { kind: 'alt' }
  return { kind: 'local', path: segments.join('/') }
}

/** Swaps every local image of `html` for its loaded url, marking it lazy, and
 * replaces any image that cannot be served locally with its alt text. */
export async function resolveDocumentImages(
  html: string,
  filePath: string,
  load: ImageLoader,
): Promise<string> {
  const template = document.createElement('template')
  template.innerHTML = html
  const images = Array.from(template.content.querySelectorAll('img'))
  if (images.length === 0) return html
  const requests = new Map<string, Promise<string | null>>()
  const loadOnce = (path: string): Promise<string | null> => {
    let pending = requests.get(path)
    if (pending === undefined) {
      pending = load(path).catch(() => null)
      requests.set(path, pending)
    }
    return pending
  }
  const resolved = await Promise.all(
    images.map(async (image) => {
      const target = resolveDocImage(filePath, image.getAttribute('src') ?? '')
      const alt = (image.getAttribute('alt') ?? '').trim()
      if (target.kind === 'data') return { image, keep: true, url: null as string | null, alt }
      if (target.kind === 'alt') return { image, keep: false, url: null, alt }
      const url = await loadOnce(target.path)
      return { image, keep: url !== null, url, alt }
    }),
  )
  for (const item of resolved) {
    if (!item.keep) {
      if (item.alt !== '') item.image.replaceWith(document.createTextNode(item.alt))
      else item.image.remove()
      continue
    }
    if (item.url !== null) item.image.setAttribute('src', item.url)
    item.image.setAttribute('loading', 'lazy')
  }
  return template.innerHTML
}

/** Wraps every literal case-insensitive occurrence of `query` in the document's
 * text nodes with a mark, marking the `active` occurrence for scrolling. */
export function highlightDocumentFind(html: string, query: string, active: number): string {
  if (query === '') return html
  const template = document.createElement('template')
  template.innerHTML = html
  const walker = document.createTreeWalker(template.content, NodeFilter.SHOW_TEXT)
  const nodes: Text[] = []
  while (walker.nextNode()) {
    if (walker.currentNode instanceof Text) nodes.push(walker.currentNode)
  }
  const escaped = query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const pattern = new RegExp(escaped, 'gi')
  let index = 0
  let changed = false
  for (const node of nodes) {
    const parent = node.parentElement
    if (parent !== null && parent.closest('script, style, mark') !== null) continue
    const text = node.data
    const matches: { index: number; text: string }[] = []
    pattern.lastIndex = 0
    let found = pattern.exec(text)
    while (found !== null) {
      if (found[0].length === 0) pattern.lastIndex += 1
      else matches.push({ index: found.index, text: found[0] })
      found = pattern.exec(text)
    }
    if (matches.length === 0) continue
    const fragment = document.createDocumentFragment()
    let cursor = 0
    for (const match of matches) {
      if (match.index > cursor) {
        fragment.appendChild(document.createTextNode(text.slice(cursor, match.index)))
      }
      const mark = document.createElement('mark')
      mark.className = index === active ? 'fd-find-hit fd-find-active' : 'fd-find-hit'
      mark.textContent = match.text
      fragment.appendChild(mark)
      index += 1
      cursor = match.index + match.text.length
    }
    if (cursor < text.length) fragment.appendChild(document.createTextNode(text.slice(cursor)))
    node.parentNode?.replaceChild(fragment, node)
    changed = true
  }
  return changed ? template.innerHTML : html
}

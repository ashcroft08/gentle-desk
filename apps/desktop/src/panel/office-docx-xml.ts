// Shared XML helpers of the DOCX fidelity modules (docx-fidelity T1/T2):
// namespace-agnostic element names, child/attribute lookups and escaping.

export function nameOf(el: Element): string {
  return el.localName ?? el.nodeName.replace(/^.*:/, '')
}

export function childOf(el: Element, tag: string): Element | null {
  for (const child of Array.from(el.children)) if (nameOf(child) === tag) return child
  return null
}

export function attrOf(el: Element, name: string): string | null {
  return el.getAttribute(`w:${name}`) ?? el.getAttribute(name)
}

export function tags(root: Document | Element, tag: string): Element[] {
  const out: Element[] = []
  const stack: Element[] = []
  const pushChildren = (el: Element): void => {
    for (let i = el.children.length - 1; i >= 0; i--) stack.push(el.children[i])
  }
  if (root.nodeType === 9) {
    const docEl = (root as Document).documentElement
    if (docEl) stack.push(docEl)
  } else pushChildren(root as Element)
  for (let node = stack.pop(); node; node = stack.pop()) {
    if (nameOf(node) === tag) out.push(node)
    pushChildren(node)
  }
  return out
}

export function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;')
}

/** An OOXML on/off property: present without `val` or with a truthy value. */
export function flagOn(el: Element | null): boolean {
  if (!el) return false
  const value = el.getAttribute('w:val') ?? el.getAttribute('val')
  if (value === null) return true
  return !['0', 'false', 'off', 'none'].includes(value.toLowerCase())
}

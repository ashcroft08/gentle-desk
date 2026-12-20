// The composer's `[img#N]` markers as drawn tokens (composer-queued-redesign
// T2): the mirror behind the textarea styles each exact marker as a chip with
// the image glyph and `#N`, the way gentle-shell-gpui draws an input token.
// Only exact `[img#<positive integer>]` markers are tokens; the textarea value
// stays plain text with the same markers.

export type TextToken =
  | { kind: 'text'; value: string }
  | { kind: 'image'; n: number }

const MARKER = /\[img#([1-9]\d*)\]/g

/** Splits `text` into plain runs and image marker tokens, in order. */
export function splitMarkers(text: string): TextToken[] {
  const tokens: TextToken[] = []
  let at = 0
  for (const match of text.matchAll(MARKER)) {
    const index = match.index ?? 0
    if (index > at) tokens.push({ kind: 'text', value: text.slice(at, index) })
    tokens.push({ kind: 'image', n: Number(match[1]) })
    at = index + match[0].length
  }
  if (at < text.length) tokens.push({ kind: 'text', value: text.slice(at) })
  return tokens
}

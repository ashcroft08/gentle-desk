// The composer box's vertical rhythm: the maintainer's screenshot showed a
// single typed line followed by a band of empty space before the button row.
// Two causes, both CSS: the textarea is an inline-block sitting on the line
// box's baseline (which leaves a descender gap under it), and the box's own
// padding and gap left ~20px between the text and the row's glyphs.
// jsdom lays nothing out, so the rules are pinned as TEXT.

import { describe, expect, it } from 'vitest'
import { APP_CSS } from '../styles/sheet'

/** The body of the rule whose selector is `selector`, in the app sheet. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = APP_CSS.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

describe('the composer box keeps the typed line close to the button row', () => {
  it('draws the textarea as a block so no baseline descender gap sits under it', () => {
    expect(rule('.composer textarea')).toContain('display: block')
  })

  it('tightens the box padding and the gap above the row', () => {
    const composer = rule('.composer')

    expect(composer).toContain('gap: 4px')
    expect(composer).toContain('padding: 8px 12px 6px 16px')
  })

  // The mirror draws the visible glyphs over the transparent textarea: both
  // keep the same padding or the caret drifts off the mirrored text.
  it('keeps the mirror and the textarea on the same padding', () => {
    expect(rule('.msg-mirror')).toContain('padding: 4px 0')
    expect(rule('.composer textarea')).toContain('padding: 4px 0')
  })
})

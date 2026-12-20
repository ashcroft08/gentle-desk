// The Working mark TURNS (the maintainer, 2026-12-13): a chat working in the
// background has to read as motion from the sidebar alone, without opening it.
// The arc the design draws is the spinner the chat's own working line draws
// (`tc-spin`), so the rule is read as TEXT the way `chat/chrome-styles.test.ts`
// reads app.css: jsdom lays nothing out, and a motion the app states once is a
// decision to pin, not a drawing to measure. The other five marks stay still:
// their own classes carry no animation at all.

import { describe, expect, it } from 'vitest'
import { APP_CSS } from '../styles/sheet'

/** The body of the first rule whose selector is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = APP_CSS.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

/** The body of a block that holds rules of its own, matched by its braces. */
function block(at: string): string {
  const start = APP_CSS.indexOf(at)
  if (start < 0) return ''
  const open = APP_CSS.indexOf('{', start)
  let depth = 0
  for (let index = open; index < APP_CSS.length; index += 1) {
    if (APP_CSS[index] === '{') depth += 1
    else if (APP_CSS[index] === '}') {
      depth -= 1
      if (depth === 0) return APP_CSS.slice(open + 1, index)
    }
  }
  return ''
}

describe('the Working mark turns', () => {
  it('spins the arc at the speed of the chat\'s own spinner', () => {
    const arc = rule('.mark.m-working path')

    expect(arc).toContain('animation: tc-spin 0.9s linear infinite')
  })

  it('turns the arc around the viewBox centre, not around the corner of the svg', () => {
    const arc = rule('.mark.m-working path')

    expect(arc).toContain('transform-box: view-box')
    expect(arc).toContain('transform-origin: center')
  })

  it('turns all the way round', () => {
    expect(block('@keyframes tc-spin')).toMatch(/rotate\(360deg\)/)
  })

  it('stays still for a reader who asked for reduced motion', () => {
    expect(block('@media (prefers-reduced-motion: reduce)')).toMatch(
      /\*\s*\{[^}]*animation:\s*none\s*!important/,
    )
  })

  it('leaves the five still marks without an animation of their own', () => {
    for (const still of ['m-queued', 'm-opening', 'm-reply', 'm-attn', 'm-ended']) {
      expect(rule(`.mark.${still}`), still).toBe('')
      expect(rule(`.mark.${still} path`), still).toBe('')
    }
  })
})

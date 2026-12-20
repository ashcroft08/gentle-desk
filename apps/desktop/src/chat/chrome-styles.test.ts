// The chat chrome's own rules (S1, S2), read as TEXT the way
// `whats-new/stylesheet.test.ts` reads them: jsdom lays nothing out, and a rule
// the app states once is a decision to pin, not a drawing to measure. What the
// components DREW is pinned next door (`mark-pulse.test.ts`, `Header.test.ts`).
//
// 01a is the source of every rule below: the Working mark's 1.2s pulse (killed
// by reduced motion), the spacer that pins the header's icon buttons to the right
// edge, and the narrow-window steps the header takes at 900px. The switch those
// rules used to size is gone (status-panel S11), so its two rules went with it,
// and the row's height is now ONE token the status panel reads too.

import { describe, expect, it } from 'vitest'
import { APP_CSS } from '../styles/sheet'
import PANEL_TABS from '../panel/PanelTabs.svelte?raw'

/** The body of the first rule whose selector is exactly `selector`, in `sheet`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

/** The body of the first rule whose selector is exactly `selector`, in app.css. */
function rule(selector: string): string {
  return ruleIn(APP_CSS, selector)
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

describe('the Working pulse (S1)', () => {
  it('animates the Working mark on the class the components draw', () => {
    const working = rule('.mark.m-working')

    expect(working).toContain('animation: pulse 1.2s ease-in-out infinite')
  })

  it('breathes to 35% opacity at the halfway point', () => {
    const pulse = block('@keyframes pulse')

    expect(pulse).toContain('50%')
    expect(pulse).toContain('opacity: 0.35')
  })

  it('stops for a reader who asked for reduced motion', () => {
    const reduced = block('@media (prefers-reduced-motion: reduce)')

    expect(reduced).not.toBe('')
    expect(reduced).toMatch(/\.mark\.m-working\s*\{[^}]*animation:\s*none/)
  })
})

describe('the header row (S2)', () => {
  it('pins the header controls to the right edge with the one flexible spacer', () => {
    const spacer = rule('.mh .sp')

    expect(spacer).toContain('flex: 1')
    // Nothing sizes the removed tablist any more: its rules went with it (S11).
    expect(rule('.mh .seg')).toBe('')
  })

  it('keeps the row on one line, with the title free to truncate', () => {
    expect(rule('.mh')).toContain('flex-wrap: nowrap')
    expect(rule('.mh h1')).toContain('text-overflow: ellipsis')
    expect(rule('.mh h1')).toContain('min-width: 0')
  })

  it('tightens the row on a narrow window instead of crushing the icons', () => {
    const narrow = block('@media (max-width: 900px)')

    // Both bars tighten together: the media query moves the ONE token, not one row.
    expect(narrow).toMatch(/:root\s*\{[^}]*--chrome-row-h:\s*48px/)
    expect(narrow).not.toMatch(/\.mh\s*\{[^}]*height:\s*48px/)
    expect(narrow).toMatch(/\.mh\s*\{[^}]*padding:\s*0 12px/)
    expect(narrow).toMatch(/\.mh h1\s*\{[^}]*font-size:\s*14px/)
  })

  it('gives the inline rename the title slot', () => {
    expect(rule('.mh .rn')).toContain('flex: 1')
    expect(rule('.mh .rn')).toContain('min-width: 0')
  })
})

// The maintainer, looking at the real window: «podemos cuadrar la linea del header
// del chat con la linea del panel». Both bars are drawn in different files - the
// chat's header in app.css, the panel's tablist in its own component - so the ONE
// height lives in the root token and this file pins that both read it.
describe('the one height of the two top bars', () => {
  it('declares the height once, as a root token', () => {
    expect(rule(':root')).toContain('--chrome-row-h: 52px')
  })

  it('makes the chat header and the panel tablist read that one token', () => {
    expect(rule('.mh')).toContain('height: var(--chrome-row-h)')
    expect(ruleIn(PANEL_TABS, '.sp-tabs')).toContain('height: var(--chrome-row-h)')
  })

  it('counts the 1px border inside both heights, so the two lines land on one y', () => {
    // Both rows are border-box (the app's one `*` rule), and in each the last pixel
    // IS the border, so a shared height puts the two borders on the same y.
    expect(rule('*')).toContain('box-sizing: border-box')
    expect(rule('.mh')).toMatch(/border-bottom:\s*1px solid var\(--border\)/)
    expect(ruleIn(PANEL_TABS, '.sp-tabs')).toMatch(/border-bottom:\s*1px solid var\(--border\)/)
  })

  it('fits the tab content inside that height instead of growing it', () => {
    const tab = ruleIn(PANEL_TABS, '.sp-tabs button')

    // The row's height is the row's, never the tabs': the icon, the label and the
    // count centre in it, and the underline stays the tab's own last 2px.
    expect(tab).toContain('justify-content: center')
    expect(tab).toContain('padding: 0 2px')
    expect(tab).toContain('border-bottom: 2px solid transparent')
  })
})

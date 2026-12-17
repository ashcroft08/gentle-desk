// The phone's frame as TEXT (phone-access S5, artboard 02-pwa.html).
//
// jsdom lays nothing out, so the three defects the maintainer found on a real
// phone (Android Chrome, 360 CSS px) are pinned here the way the window pins its
// own geometry (`src/layout.test.ts`): from the stylesheet's bytes. What this
// file cannot see - and says so - is the rendered result: only a phone confirms
// that no bar is drawn and that nothing is cut.
//
// The phone's stylesheet comes in as `?raw` text, the way the window's own
// stylesheet rules are pinned (`chat/chrome-styles.test.ts`, `layout.test.ts`):
// no Node API is used, so `svelte-check` needs no `@types/node` to read it.
//
// The three rules the cases below hold:
//
// - A card (screen A) is a COLUMN: its group header on a line of its own, its
//   chat rows full width under it. The window's own `.pwa-box`-shaped composer
//   row is a flex row, and a second block with the same name turned every inbox
//   card into one: header bottom-left, the row pushed into the right half and
//   truncated.
// - The thread (screen B) never widens the screen. The window's `.md` has no
//   wrap rule - it lives in a column wider than any of its rows - so on a phone a
//   long token or a table pushed the thread's content past its scroll box, which
//   showed a horizontal bar and let a sideways swipe cut the text on the left.
// - The box (screens E/F) shows no bar inside itself. The bar was the textarea's
//   own scrollbar, drawn because its height floor (32px, border-box) was one pixel
//   shorter than one line plus its padding; the box now keeps it hidden until the
//   draft passes the box's maximum.
import { describe, expect, it } from 'vitest'
import PHONE_CSS from './phone.css?raw'

/** Every body declared for `selector`, so a name declared twice is visible. */
function bodiesOf(selector: string): string[] {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const at = new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`, 'g')
  return [...PHONE_CSS.matchAll(at)].map((match) => match[1])
}

/** The one body declared for `selector`: a second block is a collision, not a rule. */
function rule(selector: string): string {
  const bodies = bodiesOf(selector)
  expect(bodies, `rules declared for ${selector}`).toHaveLength(1)
  return bodies[0]
}

describe('the inbox card (A)', () => {
  // The maintainer's screenshot: inside each card the header and the first chat
  // sat SIDE BY SIDE - the header bottom-left, the row pushed into the right half
  // and truncated - because the composer's box wore the same name and made every
  // card a flex row.
  it('is one block, and a column: the header line, then its rows', () => {
    expect(rule('.pwa-box')).not.toContain('display: flex')
    expect(rule('.pwa-box')).toContain('overflow: hidden')
  })

  it('leaves the composer its own row, under its own name', () => {
    expect(rule('.pwa-entry')).toContain('display: flex')
    expect(rule('.pwa-entry')).toContain('align-items: flex-end')
    // The row is the entry's, never the card's: one name cannot be both.
    expect(bodiesOf('.pwa-box')).not.toContain(rule('.pwa-entry'))
  })

  // The cards grew once they were a column, so the list scrolls in its OWN box:
  // the window's stylesheet turns the page's own scroll off (`body` overflow).
  it('scrolls the four cards in the list box, never the page', () => {
    const list = rule('.pwa-list')
    expect(list).toContain('overflow-y: auto')
    expect(list).toContain('overflow-x: hidden')
    expect(list).toContain('min-height: 0')
  })
})

describe('the thread (B)', () => {
  // The measured cause, at 360 CSS px in Chrome: the desktop's `.md table` drew a
  // table 445px wide inside a 328px column, which made the thread's content 461px
  // wide inside a 360px scroll box - the bar at the bottom of the thread, and the
  // sideways swipe that cut a cell, a code block and "bagent_run" on the left.
  it('wraps a token too long for the column instead of widening it', () => {
    expect(rule('.pwa-thread .md')).toContain('overflow-wrap: anywhere')
  })

  it('gives a table its own scroll box, as a code block already has one', () => {
    const table = rule('.pwa-thread .md table')
    expect(table).toContain('display: block')
    expect(table).toContain('max-width: 100%')
    expect(table).toContain('overflow-x: auto')
    expect(rule('.pwa-thread .md pre')).toContain('max-width: 100%')
  })

  // A flex child's automatic minimum is its content's, unless it can shrink; and a
  // box whose `overflow-y` is not `visible` computes `overflow-x: auto`, which is
  // the bar itself. Both are pinned.
  it('can shrink below its content and never scrolls sideways itself', () => {
    expect(rule('.pwa-scroll')).toContain('min-width: 0')
    expect(rule('.pwa-scroll')).toContain('overflow-x: hidden')
    expect(rule('.pwa-thread')).toContain('min-width: 0')
    expect(rule('.pwa-a')).toContain('min-width: 0')
  })

  it('keeps the reused rows inside the column', () => {
    expect(rule('.pwa-thread .tool-card')).toContain('max-width: 100%')
    expect(rule('.pwa-thread .think-row')).toContain('max-width: 100%')
  })
})

describe('the composer dock spacing', () => {
  it('keeps the hint tight under the box and the safe-area floor intact', () => {
    expect(rule('.pwa-dock')).toContain('padding: 8px 12px 6px')
    expect(PHONE_CSS).toMatch(/\.pwa-hint,\s*\.pwa-note\s*\{[^}]*margin:\s*4px 4px 0/)
    expect(rule('.pwa-app')).toContain('padding-bottom: var(--pwa-bottom)')
    expect(PHONE_CSS).toMatch(/--pwa-bottom: max\(env\(safe-area-inset-bottom, 0px\), 48px\)/)
  })
})

describe('the view clips stray overflow (S1)', () => {
  it('keeps anything that overflows a view out of the shell bottom padding', () => {
    expect(rule('.pwa-view')).toContain('overflow: hidden')
  })
})

describe('the header bell (T9)', () => {
  it('is a 44px target with a green dot when active', () => {
    expect(rule('.pwa-bell')).toContain('width: 44px')
    expect(rule('.pwa-bell')).toContain('height: 44px')
    expect(rule('.pwa-bell')).toContain('position: relative')
    expect(rule('.pwa-bell-dot')).toContain('background: var(--success)')
  })
})

describe('the reconnecting Chats chip (phone-redesign T2)', () => {
  it('maps the reconnecting marker to the theme warning token', () => {
    expect(rule('.pwa-online.reconnecting .pwa-online-dot')).toContain('background: var(--warning)')
  })
})

describe('the new chat and options targets (phone-new-chat T3)', () => {
  it('draws the header + and the row three dots as 44px targets', () => {
    const plus = rule('.pwa-new')
    expect(plus).toContain('width: 44px')
    expect(plus).toContain('height: 44px')
    const more = rule('.pwa-more')
    expect(more).toContain('width: 44px')
    expect(more).toContain('height: 44px')
  })
})

describe('the attachment clip (phone-attachments A)', () => {
  it('is a 44px target left of the composer box', () => {
    const clip = rule('.pwa-clip')
    expect(clip).toContain('width: 44px')
    expect(clip).toContain('height: 44px')
  })
})

describe('the composer box (E/F)', () => {
  // The maintainer's screenshot: a small grey bar at the right edge INSIDE the
  // empty box. It is the textarea's own scrollbar (`*::-webkit-scrollbar`, 10px),
  // drawn for the one pixel between a 21px line and the 20px a 32px border-box
  // leaves for it.
  it('keeps the bar hidden until the draft passes the box maximum', () => {
    const box = rule('.pwa-ta')
    expect(box).toContain('overflow-y: hidden')
    expect(box).toContain('min-width: 0')
    expect(box).not.toContain('overflow-y: auto')
    expect(rule('.pwa-ta.pwa-ta-full')).toContain('overflow-y: auto')
  })
})

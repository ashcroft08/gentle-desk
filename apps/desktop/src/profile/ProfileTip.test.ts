// The tooltip bubble's own SIZE, and the window's right edge (T6's redesign, the
// maintainer's screenshots): the `...` menu's note, the foot's Cancelar and the
// Orquestador/Fallback section hints all opened as a narrow vertical strip, one
// word per line.
//
// The cause is geometry, not copy. `.ptipwrap` is an `inline-flex` box as narrow
// as the control it carries (a 24 px glyph, a button, a section title) and the
// bubble is `position: absolute` inside it, so a bubble with only a `max-width`
// shrinks to the containing block's width; `white-space: normal` then wraps every
// word. The fix is a rule of its own - the bubble is as wide as its TEXT
// (`width: max-content`, still capped at 320 px) - plus the right edge: a control
// near the window's right edge opens the bubble the other way (`.ptip.end`,
// anchored to the control's right edge), re-measured each time it opens.
//
// jsdom lays nothing out, and this project's Vitest turns every stylesheet but
// theme.css/app.css into an empty module, so the rule is read as TEXT out of the
// component's own `<style>` block with its comments stripped - the way
// `chat/chrome-styles.test.ts` reads app.css. What the test checks in the DOM is
// the class the component draws; what that class means is pinned here.
import '../test-support/dom-env'
import { afterEach, describe, expect, it } from 'vitest'
import { createRawSnippet } from 'svelte'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import ProfileTip from './ProfileTip.svelte'
import SOURCE from './ProfileTip.svelte?raw'

const TEXT = 'Abri esto en un chat nuevo.'

/** The component's own sheet, without the prose that explains it. */
const SHEET = SOURCE.slice(SOURCE.indexOf('<style>'), SOURCE.indexOf('</style>')).replace(
  /\/\*[\s\S]*?\*\//g,
  '',
)

/** The body of the rule whose selector is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = SHEET.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

/** A box jsdom does not compute, mutable so a test can move a control. */
type Box = { left: number; width: number }

/** Report these boxes when the component measures; jsdom reports all of them 0. */
function boxes(entries: Array<[HTMLElement, Box]>): () => void {
  const original = HTMLElement.prototype.getBoundingClientRect
  HTMLElement.prototype.getBoundingClientRect = function rect(this: HTMLElement): DOMRect {
    const hit = entries.find(([node]) => node === this)
    if (hit === undefined) return original.call(this)
    return new DOMRect(hit[1].left, 0, hit[1].width, 20)
  }
  return () => {
    HTMLElement.prototype.getBoundingClientRect = original
  }
}

/** A bubble's own chrome, drawn as a real button, which is what a user hovers. */
function draw(target?: HTMLElement) {
  const children = createRawSnippet(() => ({ render: () => '<button>Control</button>' }))
  return render(ProfileTip, { props: { text: TEXT, children }, ...(target === undefined ? {} : { target }) })
}

/** The wrapper and the bubble, at `left`, the bubble 300 px wide. */
function place(left: number): { wrap: HTMLElement; tip: HTMLElement; box: Box } {
  const wrap = document.querySelector<HTMLElement>('.ptipwrap')
  const tip = document.querySelector<HTMLElement>('.ptip')
  if (wrap === null || tip === null) throw new Error('the tooltip drew no wrapper and no bubble')
  const box: Box = { left, width: 60 }
  boxes([
    [wrap, box],
    [tip, { left, width: 300 }],
  ])
  return { wrap, tip, box }
}

/** The one control the snippet above drew. */
const control = (): HTMLElement => screen.getByRole('button', { name: 'Control' })

/** Fixtures this file put around a component, removed whatever a test did. */
const scratch: HTMLElement[] = []

/** A column that scrolls sideways, as the profile's own body does. */
function column(left: number, width: number): HTMLElement {
  const column = document.createElement('div')
  column.style.overflowX = 'auto'
  column.getBoundingClientRect = () => new DOMRect(left, 0, width, 800)
  document.body.appendChild(column)
  scratch.push(column)
  return column
}

afterEach(() => {
  cleanup()
  for (const node of scratch.splice(0)) node.remove()
})

describe('the bubble is as wide as its text', () => {
  it('sets the width from the text and keeps the 320 px cap', () => {
    const tip = rule('.ptip')

    expect(tip).toContain('width: max-content')
    expect(tip).toContain('max-width: 320px')
  })

  it('draws the bubble under the component`s own class, so the rule reaches it', () => {
    const { container } = draw()
    const tip = container.querySelector('.ptip')

    expect(tip?.getAttribute('role')).toBe('tooltip')
    expect(tip?.textContent).toBe(TEXT)
  })
})

// The wrapper's display is the CONSUMER's (`T6`'s redesign, the `...` menu): it is
// an `inline-flex` box by default, but a consumer that needs it to be a block - the
// menu's items, which stack - cannot win against the scoped `.ptipwrap` rule from
// its own sheet (scoped specificity (0,2,0) beats a consumer's `:global` (0,1,0)).
// So the display travels through a custom property of this component's own name:
// nothing sets it here, and every existing consumer keeps `inline-flex`.
describe('the wrapper`s display', () => {
  it('declares it through its own property, defaulting to inline-flex', () => {
    expect(rule('.ptipwrap')).toContain('display: var(--ptip-display, inline-flex)')
  })

  it('keeps the wrapper a positioning box, which is the rest of the rule', () => {
    const wrap = rule('.ptipwrap')

    expect(wrap).toContain('position: relative')
    expect(wrap).toContain('align-items: center')
  })
})

describe('the window`s right edge', () => {
  it('anchors to the control`s right edge when the bubble would leave the window', async () => {
    draw()
    const { tip } = place(window.innerWidth - 40)

    await fireEvent.mouseEnter(control())

    expect(tip.classList.contains('end')).toBe(true)
    expect(rule('.ptip.end')).toContain('right: 0')
    expect(rule('.ptip.end')).toContain('left: auto')
  })

  it('keeps the control`s left edge when there is room for the bubble', async () => {
    draw()
    const { tip } = place(100)

    await fireEvent.mouseEnter(control())

    expect(tip.classList.contains('end')).toBe(false)
  })

  it('measures again every time it opens', async () => {
    draw()
    const { tip, box } = place(100)

    await fireEvent.mouseEnter(control())
    expect(tip.classList.contains('end')).toBe(false)

    await fireEvent.mouseLeave(control())
    box.left = window.innerWidth - 40
    await fireEvent.mouseEnter(control())

    expect(tip.classList.contains('end')).toBe(true)
  })
})

// THE HIDDEN BUBBLE THE SCROLLER USED TO COUNT (the maintainer's report): it was
// anchored at the control's LEFT edge (`left: 0`), as wide as its text and up to
// 320 px, and closed only by `visibility` - so the box was still there, still
// reaching past the card, and the profile's own scroller drew a horizontal bar
// with nothing visible to scroll to. Closed, it now hangs from the control's
// RIGHT edge, where an invisible box can only reach back over the card.
describe('the bubble the scroller cannot see', () => {
  it('hangs from the control`s right edge while it is closed', () => {
    const closed = rule('.ptip')

    expect(closed).toContain('right: 0')
    expect(closed).toContain('left: auto')
  })

  it('grows from the control`s left edge again while it is open', () => {
    const open = rule('.ptip.on')

    expect(open).toContain('left: 0')
    expect(open).toContain('right: auto')
  })

  // The status panel's 320 px column leaves the profile narrower than the window,
  // so the edge is the COLUMN's: `place` asked the window and left the bubble
  // hanging right, past the column, while it was shown.
  it('flips at the column`s edge even though the bubble fits in the window', async () => {
    draw(column(0, 500))
    const { tip } = place(400)

    await fireEvent.mouseEnter(control())

    expect(tip.classList.contains('end')).toBe(true)
    expect(400 + 300).toBeLessThan(window.innerWidth)
  })

  it('keeps the control`s left edge while the column has room for the bubble', async () => {
    draw(column(0, 2000))
    const { tip } = place(100)

    await fireEvent.mouseEnter(control())

    expect(tip.classList.contains('end')).toBe(false)
  })
})

describe('what it already promised', () => {
  it('opens on hover and on focus, closes on leave and on blur, described by the bubble', async () => {
    const { container } = draw()
    const tip = container.querySelector('.ptip')

    expect(control().getAttribute('aria-describedby')).toBe(tip?.id)
    expect(tip?.getAttribute('aria-hidden')).toBe('true')
    expect(tip?.classList.contains('on')).toBe(false)

    await fireEvent.mouseEnter(control())
    expect(tip?.classList.contains('on')).toBe(true)

    await fireEvent.mouseLeave(control())
    expect(tip?.classList.contains('on')).toBe(false)

    await fireEvent.focus(control())
    expect(tip?.classList.contains('on')).toBe(true)

    await fireEvent.blur(control())
    expect(tip?.classList.contains('on')).toBe(false)
  })
})

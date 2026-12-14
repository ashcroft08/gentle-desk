// WHERE A FLOATING BOX MUST STOP (profile-management's tooltip and picker
// popover; the maintainer's «en la app de escritorio en perfil se crea un scroll
// horizontal innecesario»). The box a bubble or a picker opens into is
// `position: absolute`, so it is drawn over the card but still counted by the
// profile's own scroller while it reaches past that scroller's right edge - and
// the app draws a horizontal scrollbar with nothing the reader could scroll to.
// The edge it must respect is the COLUMN's, not the window's: with the status
// panel open the column ends 320 px before the window does.
//
// jsdom lays nothing out, so every box here is stubbed; what is pinned is which
// box the helper asks and how the answer is read.
import '../test-support/dom-env'
import { afterEach, describe, expect, it } from 'vitest'
import { passesEdge, scrollRight } from './edges'

/** Report this box for these elements while the test runs; jsdom reports 0. */
function stub(entries: Array<[Element, number, number]>): void {
  for (const [node, left, width] of entries) {
    node.getBoundingClientRect = () => new DOMRect(left, 0, width, 20)
  }
}

afterEach(() => {
  document.body.innerHTML = ''
})

/** A record inside a column that scrolls sideways, which is the profile's body. */
function column(overflow: string, left: number, width: number) {
  document.body.innerHTML = `<div class="column" style="overflow-x: ${overflow}"><div class="card"><span class="box"></span></div></div>`
  const column = document.querySelector<HTMLElement>('.column')
  const box = document.querySelector<HTMLElement>('.box')
  if (column === null || box === null) throw new Error('the fixture drew no column and no box')
  stub([[column, left, width]])
  return { column, box }
}

describe('the edge a floating box stops at', () => {
  it('names the column`s right edge, never the window`s', () => {
    const { box } = column('auto', 300, 600)

    // 900 is the column's right edge; the window jsdom reports is wider.
    expect(scrollRight(box)).toBe(900)
    expect(scrollRight(box)).toBeLessThan(window.innerWidth)
  })

  it('falls back to the window when nothing between it and the page scrolls', () => {
    const { box } = column('visible', 300, 600)

    expect(scrollRight(box)).toBe(window.innerWidth)
  })

  it('counts a column that clips as an edge too, because it cuts the box', () => {
    const { box } = column('hidden', 300, 600)

    expect(scrollRight(box)).toBe(900)
  })
})

describe('whether a box of a width at a place passes that edge', () => {
  it('passes it when the box reaches beyond it, which is the scrollbar', () => {
    expect(passesEdge(300, 300, 500)).toBe(true)
  })

  it('does not while the box still fits', () => {
    expect(passesEdge(100, 300, 500)).toBe(false)
  })

  it('counts touching the edge as fitting, as the window rule always did', () => {
    expect(passesEdge(200, 300, 500)).toBe(false)
  })
})

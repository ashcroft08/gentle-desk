// WHERE THE COMPOSER'S PICKER LANDS (the maintainer's clipped model picker):
// the popover used to hang from the pill's RIGHT edge (`right: 0`), so the pill
// near the composer's left opened a 320 px list leftward, past the chat column
// and behind the sidebar, where `.main { overflow: clip }` cut its first
// letters off. The placement is a pure function so every window shape can be
// checked without a browser: it shifts the box back inside the column, and caps
// its width when the column is narrower than the list.
import { afterEach, describe, expect, it } from 'vitest'
import {
  POPOVER_EDGE_GAP,
  placePopover,
  popoverBounds,
  type PopoverBounds,
} from './popover-position'

/** Report this box for these elements while the test runs; jsdom reports 0. */
function stub(entries: Array<[Element, number, number]>): void {
  for (const [node, left, width] of entries) {
    node.getBoundingClientRect = () => new DOMRect(left, 0, width, 20)
  }
}

afterEach(() => {
  document.body.innerHTML = ''
})

describe('placing the composer popover inside its column', () => {
  it('keeps the original right alignment when it fits', () => {
    const bounds: PopoverBounds = { left: 280, right: 1000 }

    expect(placePopover({ left: 600, right: 700 }, 200, bounds)).toEqual({
      left: 500,
      maxWidth: 200,
    })
  })

  it('moves right when the left side would cross the clipping edge (maintainer screenshot)', () => {
    // The pill sits near the chat column's left edge; right-aligning a 320 px
    // popover to it put its left edge before the column start.
    const bounds: PopoverBounds = { left: 280, right: 1200 }
    const placement = placePopover({ left: 330, right: 460 }, 320, bounds)

    expect(placement.left).toBe(bounds.left + POPOVER_EDGE_GAP)
    expect(placement.left).toBeGreaterThan(bounds.left)
    expect(placement.left + placement.maxWidth).toBeLessThanOrEqual(bounds.right)
  })

  it('moves left when the right side would cross the column edge', () => {
    const bounds: PopoverBounds = { left: 280, right: 800 }
    const placement = placePopover({ left: 760, right: 795 }, 320, bounds)

    expect(placement.left + placement.maxWidth).toBeLessThanOrEqual(
      bounds.right - POPOVER_EDGE_GAP,
    )
    expect(placement.left).toBeGreaterThanOrEqual(bounds.left + POPOVER_EDGE_GAP)
  })

  it('caps the width so the whole box fits a narrow column beside the status panel', () => {
    // At the minimum window with both sidebar and status panel open the chat
    // column is only 200 px wide; a 320 px box cannot fit by moving alone.
    const bounds: PopoverBounds = { left: 280, right: 480 }
    const placement = placePopover({ left: 300, right: 400 }, 320, bounds)

    expect(placement.maxWidth).toBe(480 - 280 - POPOVER_EDGE_GAP * 2)
    expect(placement.left).toBe(bounds.left + POPOVER_EDGE_GAP)
    expect(placement.left + placement.maxWidth).toBe(bounds.right - POPOVER_EDGE_GAP)
  })

  it('never asks for more than the 320 px design cap', () => {
    const bounds: PopoverBounds = { left: 0, right: 1200 }
    const placement = placePopover({ left: 600, right: 700 }, 500, bounds)

    expect(placement.maxWidth).toBe(320)
  })
})

describe('the bounds the popover must stay inside', () => {
  it('uses the nearest clipping column edges, never the whole window', () => {
    document.body.innerHTML = `
      <div class="app" style="overflow-x: clip">
        <div class="main" style="overflow-x: clip"><span class="box"></span></div>
      </div>`
    const app = document.querySelector('.app') as HTMLElement
    const main = document.querySelector('.main') as HTMLElement
    const box = document.querySelector('.box') as HTMLElement
    stub([
      [app, 0, 1200],
      [main, 280, 600],
    ])

    expect(popoverBounds(box)).toEqual({ left: 280, right: 880 })
  })

  it('falls back to the window when no ancestor clips horizontally', () => {
    document.body.innerHTML = `<div style="overflow-x: visible"><span class="box"></span></div>`
    const box = document.querySelector('.box') as HTMLElement

    expect(popoverBounds(box)).toEqual({ left: 0, right: window.innerWidth })
  })

  it('counts a scrolling column as an edge too, because it cuts the box', () => {
    document.body.innerHTML = `<div style="overflow-x: auto"><span class="box"></span></div>`
    const column = document.querySelector('div') as HTMLElement
    const box = document.querySelector('.box') as HTMLElement
    stub([[column, 300, 500]])

    expect(popoverBounds(box)).toEqual({ left: 300, right: 800 })
  })
})

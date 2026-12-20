// Where the sidebar's two row menus put their bubble (the maintainer's report:
// «corrige esto», with the sidebar's dark theme in two pictures). Both used the
// stylesheet's BELOW placement: "Chat actions" covered the title of the row under
// it, and "Acciones del espacio de trabajo" came out cut in half, because the row
// is drawn inside the tree's own scroll box and a bubble that pokes out of the
// row's band is paint the box is allowed to clip.
//
// jsdom lays nothing out and clips nothing, so what a test CAN hold is pinned
// here: the two triggers carry the side variant (and never the below one), the
// variant's rule exists with the side anchoring - and, because the box that
// clipped it is the tree's scroll container, the one every row of this sidebar
// shares, that rule keeps the bubble INSIDE the row's own band: a 24px bubble
// centred on a 32px button of a 34px row never reaches the row's edge, so no
// scroller or frame around the sidebar can cross it.
//
// What is left to the eye is the real window: the bubble beside its button, over
// the row's own label, on a 280px sidebar - the maintainer's rebuild.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import { APP_CSS } from '../styles/sheet'
import THEME_CSS from '../theme.css?raw'
import { setLanguage } from '../i18n/language.svelte'
import { chatRow, resetTauriMock, viewState, workspaceRow } from '../test-support/tauri-mock'
import { serveSidebar } from '../test-support/sidebar'
import Sidebar from './Sidebar.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const TITLE = 'First chat'
const SESSION = 'C:\\pi\\sessions\\--dev-gentle-desk--\\2026_s1.jsonl'

/** One rule's text, by the first declaration block that follows `selector` at the
    start of a line (so a mention inside a comment, or a longer selector that only
    starts the same way, never matches). */
function rule(sheet: string, selector: string): string {
  const at = sheet.indexOf(`\n${selector} {`)
  if (at < 0) throw new Error(`no rule mentions ${selector}`)
  const end = sheet.indexOf('}', at)
  return sheet.slice(at, end)
}

/** A `height: 32px`-shaped declaration as its number of pixels. */
function pixels(body: string, property: string): number {
  const found = new RegExp(`${property}:\\s*(\\d+)px`).exec(body)
  if (found === null) throw new Error(`no ${property} in ${body}`)
  return Number(found[1])
}

/** The bubble's own height: its font's one line, then a padding on each side. */
function bubbleHeight(): number {
  const bubble = rule(APP_CSS, '.ic[data-tip]::after')
  if (!/line-height:\s*1;/.test(bubble)) throw new Error('the bubble states no line-height: 1')
  const sides = /padding:\s*(\d+)px/.exec(bubble)
  if (sides === null) throw new Error('the bubble states no padding')
  return pixels(bubble, 'font-size') + 2 * Number(sides[1])
}

/** One workspace with one chat: a tree with both rows whose menus were reported. */
function drawer(): void {
  serveSidebar({
    view: viewState({ total_sessions: 1 }),
    rows: [workspaceRow('one'), chatRow(SESSION, { title: TITLE })],
    total: 2,
  })
  setLanguage('en')
  render(Sidebar)
}

/** The button that carries a bubble, by the name only its `aria-label` gives it. */
async function trigger(name: string): Promise<HTMLElement> {
  return await screen.findByRole('button', { name })
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
})

describe("the sidebar rows' menu bubbles", () => {
  it('draws beside their button, never below the row', async () => {
    drawer()

    // The two reported ones: the chat's actions and the workspace's actions.
    for (const name of [`Chat actions for ${TITLE}`, 'Workspace actions for one']) {
      const button = await trigger(name)
      expect(button.classList.contains('tip-side')).toBe(true)
      // Below is what covered the next row's title: no trigger keeps it.
      expect(button.classList.contains('tip-r')).toBe(false)
    }
  })

  it('draws every bubble inside the tree beside its button, since the tree is the box that clips', async () => {
    drawer()
    // The rows are drawn from Rust's answer, which arrives after the mount.
    await screen.findByText(TITLE)

    const tree = document.querySelector('.tree')
    if (tree === null) throw new Error('the sidebar drew no tree')
    const inside = [...tree.querySelectorAll<HTMLElement>('[data-tip]')]

    // The workspace row's new-chat icon shares the row and the scroll box with
    // the two reported buttons: the same placement, so it cannot be the one left
    // behind. A trigger added here later is covered by the same rule.
    expect(inside.length).toBeGreaterThanOrEqual(3)
    expect(inside.map((button) => button.classList.contains('tip-side'))).toEqual(
      inside.map(() => true),
    )
  })

  it('keeps the names and the words of the two triggers, so only where the bubble hangs changed', async () => {
    drawer()

    const chat = await trigger(`Chat actions for ${TITLE}`)
    expect(chat.getAttribute('data-tip')).toBe('Chat actions')
    expect(chat.getAttribute('aria-label')).toBe(`Chat actions for ${TITLE}`)

    const workspace = await trigger('Workspace actions for one')
    expect(workspace.getAttribute('data-tip')).toBe('Workspace actions')
    expect(workspace.getAttribute('aria-label')).toBe('Workspace actions for one')
  })

  it('leaves a bubble outside the tree where it was', async () => {
    drawer()

    // The New workspace control sits in the sidebar's heading, above the scroll
    // box: nothing there clips a bubble that hangs below its button.
    const heading = await trigger('New workspace')
    expect(heading.classList.contains('tip-r')).toBe(true)
    expect(heading.classList.contains('tip-side')).toBe(false)
  })
})

describe('the stylesheet rules those bubbles are drawn with', () => {
  it('reads the real stylesheets, never an empty module', () => {
    expect(APP_CSS.length).toBeGreaterThan(500)
    expect(THEME_CSS.length).toBeGreaterThan(100)
  })

  it('anchors the side variant at the button, centred on it', () => {
    const side = rule(APP_CSS, '.ic.tip-side::after')
    expect(side).toContain('left: auto')
    // Its right edge, a gap away from the button's LEFT edge: the button sits at
    // the row's right end, so the bubble grows into the sidebar and never out of it.
    expect(side).toContain('right: calc(100% + 6px)')
    // Centred on the button, which is the row's own centre.
    expect(side).toContain('top: 50%')
    expect(side).toContain('transform: translateY(-50%)')
    // Nothing of the below placement survives in it.
    expect(side).not.toMatch(/top:\s*calc\(100%/)
    expect(side).not.toMatch(/translateX/)
  })

  it('declares the variant after the placement it replaces, since both weigh the same', () => {
    // `.ic[data-tip]::after` and `.ic.tip-side::after` are one class and one
    // pseudo-element each: only the later rule wins, so moving this block up
    // would put the bubble back under the row.
    expect(APP_CSS.indexOf('\n.ic.tip-side::after {')).toBeGreaterThan(
      APP_CSS.indexOf('\n.ic[data-tip]::after {'),
    )
  })

  it('keeps the bubble inside its own row, so the tree never cuts it', () => {
    // The row's height, the button it centres, and the bubble the button carries.
    const row = /--row-h:\s*(\d+)px/.exec(THEME_CSS)
    if (row === null) throw new Error('theme.css states no row height')
    const rowHeight = Number(row[1])
    const buttonHeight = pixels(rule(APP_CSS, '.ic'), 'height')
    const bubble = bubbleHeight()

    // A button that fits in the row, and a bubble that fits in the button.
    expect(buttonHeight).toBeLessThanOrEqual(rowHeight)
    expect(bubble).toBeLessThanOrEqual(buttonHeight)
    // Both row buttons are centred on the row (`.frow .nc`, `.frow .nm`), and the
    // side rule centres the bubble on the button: half a bubble each side stays
    // inside half a row, which is the whole of what the reported clip needs.
    for (const selector of ['.frow .nc', '.frow .nm']) {
      expect(rule(APP_CSS, selector)).toContain('top: 50%')
      expect(rule(APP_CSS, selector)).toContain('transform: translateY(-50%)')
    }
    expect(bubble / 2).toBeLessThanOrEqual(rowHeight / 2)
  })

  it('leaves the tree its one scroll box', () => {
    // The overflow stays: the list is virtualized and the tree is its only
    // scroller. The bubble is kept inside the row instead of moving this box.
    expect(rule(APP_CSS, '.tree')).toContain('overflow: auto')
  })
})

// The width of the conversation: the thread and the box under it share one
// maximum, so a wide window is used instead of leaving a narrow column in the
// middle with empty sides, and the box lines up with the messages. The
// stylesheet comes in as `?raw` text (vitest.config.ts lists it).
import { describe, expect, it } from 'vitest'
import { APP_CSS as APP_CSS_RAW } from './styles/sheet'

// The file is checked out with the platform's line endings; a selector that
// spans two lines (the window's own rule) reads as one shape here.
const APP_CSS = APP_CSS_RAW.replace(/\r\n/g, '\n')

/** One rule's body, by its exact selector. */
function ruleBody(selector: string): string {
  const start = APP_CSS.indexOf(`\n${selector} {`)
  if (start < 0) throw new Error(`no rule for ${selector}`)
  return APP_CSS.slice(start, APP_CSS.indexOf('}', start))
}

describe('the sidebar collapse (responsive-sidebar S4)', () => {
  // A grid column must be minmax(0, 1fr): a bare `1fr` cannot shrink below its
  // content's min-content, so one nowrap title or code line pushed the whole
  // chat past the window's right edge (the user's narrow-window screenshot).
  it('the conversation column can shrink below its content', () => {
    expect(ruleBody('.app')).toContain('var(--sidebar-w, 280px) minmax(0, 1fr)')
    expect(ruleBody('.main')).toContain('min-width: 0')
  })

  // With the sidebar `display: none` the main area is the grid's FIRST item, so
  // a leftover 0-width first column crushed it to nothing (the collapsed
  // screenshot). The collapsed grid is one column that takes the whole width.
  it('the collapsed layout is one full-width column and the sidebar leaves it', () => {
    const collapsed = ruleBody('.app.scollapsed')
    expect(collapsed).toContain('grid-template-columns: minmax(0, 1fr)')
    expect(collapsed).not.toMatch(/grid-template-columns:\s*0/)
    expect(ruleBody('.app.scollapsed .side')).toContain('display: none')
  })

  it('on a narrow window an open sidebar overlays the chat, one full-width column', () => {
    expect(ruleBody('.app.soverlay')).toContain('grid-template-columns: minmax(0, 1fr)')
    expect(ruleBody('.app.soverlay .side')).toContain('position: absolute')
    expect(ruleBody('.app.soverlay .side')).toContain('var(--sidebar-w, 280px)')
    expect(ruleBody('.app.soverlay .scrim')).toContain('position: absolute')
  })

  it('tracks the stored widths of the sidebar, status panel and thread drawer', () => {
    expect(ruleBody('.app.panelopen')).toContain('var(--status-w, 320px)')
    expect(ruleBody('.app.panelopen.scollapsed,\n.app.panelopen.soverlay')).toContain(
      'var(--status-w, 320px)',
    )
    expect(ruleBody('.lateral-drawer')).toContain('width: min(var(--thread-w, 360px), 70%)')
  })

  it('the toggle control exists as a real button rule', () => {
    expect(ruleBody('.side-toggle')).toContain('cursor: pointer')
  })
})

describe('the frame the window is built of', () => {
  // A rail jump brought a message into view with `scrollIntoView`, and that call
  // scrolls EVERY scrollable ancestor - an `overflow: hidden` box is not a scroll
  // container for the reader, but it is one for the browser - so the window
  // itself scrolled: header gone, brand cut, a black band at the bottom (the
  // maintainer's screenshot, thread-navigation T3). `clip` is not a scroll
  // container at all, so no call and no focus can move the frame.
  it('never lets the window or the frame containers scroll, not even by script', () => {
    for (const selector of ['html,\nbody', '#app', '.app', '.main']) {
      expect(ruleBody(selector)).toContain('overflow: clip')
    }
  })

  it('leaves no frame container a hidden scroll box to scroll', () => {
    for (const selector of ['html,\nbody', '#app', '.app', '.main']) {
      expect(ruleBody(selector)).not.toContain('overflow: hidden')
      expect(ruleBody(selector)).not.toMatch(/overflow(-[xy])?:\s*(auto|scroll)/)
    }
  })
})

describe('the conversation width', () => {  it('keeps the line in the readable band instead of filling any window', () => {
    const declared = /--chat-max:\s*(\d+)px/.exec(APP_CSS)

    expect(declared).not.toBeNull()
    // About 60 to 80 characters at this font size: the band reading research
    // agrees on. Below it the text is cramped, above it the eye loses its place.
    expect(Number(declared?.[1])).toBeGreaterThanOrEqual(700)
    expect(Number(declared?.[1])).toBeLessThanOrEqual(1000)
  })

  it('applies it to the thread and to the box, not a narrow number of their own', () => {
    expect(ruleBody('.thread-in')).toContain('max-width: var(--chat-max)')
    expect(ruleBody('.composer-dock')).toContain('var(--chat-max)')
    expect(ruleBody('.thread-in')).not.toMatch(/max-width:\s*7\d\dpx/)
    expect(ruleBody('.composer-dock')).not.toMatch(/7\d\dpx/)
  })
})

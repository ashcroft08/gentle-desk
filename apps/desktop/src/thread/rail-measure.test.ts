// The rail's live measurements, as the smallest DOM layer there is: which of the
// drawn user messages the reader can see (the band of S3), how a jump asks the
// browser to bring a row into view, and how the arrow returns to the bottom.
//
// jsdom lays nothing out and implements neither `scrollIntoView` nor `scrollTo`,
// so the tests hand each element the box they mean and stub the one call the
// component makes. The pixels themselves are never the components' decision.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { UserIndexView, UserIndexEntryView } from '../contract/bindings'
import { bandIn, glide, intoView } from './rail-measure'

/** One index entry: the id the message draws, and its row in the session. */
function entry(id: string, row: number): UserIndexEntryView {
  return { id, first_line: `the ${id} message`, row }
}

/** An index of the given entries, in a session of `rows` rows. */
function index(entries: UserIndexEntryView[], rows: number): UserIndexView {
  return { entries, rows, revision: 1 }
}

/** Hands `element` the box at `top` it would have on screen. */
function place(element: HTMLElement, top: number, height = 40): void {
  element.getBoundingClientRect = (): DOMRect => new DOMRect(0, top, 100, height)
}

/** A scroller with those article ids inside it, the reader seeing 0..300. */
function draw(ids: string[]): HTMLElement {
  const box = document.createElement('section')
  for (const id of ids) {
    const article = document.createElement('article')
    article.id = id
    box.appendChild(article)
  }
  place(box, 0, 300)
  return box
}

/** The article with that id inside `box`. */
function article(box: HTMLElement, id: string): HTMLElement {
  return box.querySelector<HTMLElement>(`#${id}`) as HTMLElement
}

/** A scroll box already at `top`, in a content of that height and that view. */
function scroller(top: number, height: number, view: number): HTMLElement {
  const box = document.createElement('section')
  Object.defineProperty(box, 'scrollHeight', { value: height, configurable: true })
  Object.defineProperty(box, 'clientHeight', { value: view, configurable: true })
  box.scrollTop = top
  return box
}

beforeEach(() => {
  window.matchMedia = ((query: string) =>
    ({
      matches: false,
      media: query,
      onchange: null,
      addListener: () => {},
      removeListener: () => {},
      addEventListener: () => {},
      removeEventListener: () => {},
      dispatchEvent: () => false,
    }) as unknown as MediaQueryList) as typeof window.matchMedia
})

afterEach(() => {
  vi.restoreAllMocks()
})

describe('the band of the visible user messages', () => {
  it('spans the index entries the reader has on screen', () => {
    const box = draw(['m1', 'm2', 'm9'])
    place(article(box, 'm1'), -20)
    place(article(box, 'm2'), 120)
    place(article(box, 'm9'), 420)

    expect(bandIn(box, index([entry('m1', 0), entry('m2', 4), entry('m9', 30)], 40))).toEqual({
      lo: 0,
      hi: 4,
    })
  })

  it('answers nothing while no user message is on screen', () => {
    const box = draw(['m1', 'm2'])
    place(article(box, 'm1'), -200)
    place(article(box, 'm2'), 900)

    expect(bandIn(box, index([entry('m1', 0), entry('m2', 4)], 40))).toBeNull()
  })

  it('reads only the rows the index names, never a reply`s own article', () => {
    const box = draw(['m1', 'a1'])
    place(article(box, 'm1'), -200)
    place(article(box, 'a1'), 40)

    expect(bandIn(box, index([entry('m1', 0)], 40))).toBeNull()
  })

  it('answers nothing for a provisional thread, which carries no index', () => {
    const box = draw(['m1'])
    place(article(box, 'm1'), 10)

    expect(bandIn(box, null)).toBeNull()
  })
})

describe('a jump into the drawn rows', () => {
  it('moves the thread`s own box, smoothly unless motion was refused', () => {
    const box = scroller(300, 2000, 500)
    const scrollTo = vi.fn()
    box.scrollTo = scrollTo
    const element = document.createElement('article')
    place(box, 0, 500)
    place(element, 700)

    intoView(box, element)

    // 300 + 700, inside the box's own [0, 1500].
    expect(scrollTo).toHaveBeenCalledWith({ top: 1000, behavior: 'smooth' })
  })

  it('never asks the browser to bring the row into view', () => {
    // `scrollIntoView` scrolls EVERY scrollable ancestor, a `hidden` frame
    // included: that call is what scrolled the whole window up.
    const element = document.createElement('article')
    const scroll = vi.fn()
    element.scrollIntoView = scroll
    const box = scroller(0, 2000, 500)

    intoView(box, element)

    expect(scroll).not.toHaveBeenCalled()
  })

  it('stays inside the box at both ends', () => {
    const box = scroller(20, 2000, 500)
    place(box, 0, 500)
    const above = document.createElement('article')
    place(above, -900)

    intoView(box, above)
    expect(box.scrollTop).toBe(0)

    const below = document.createElement('article')
    place(below, 1900)
    intoView(box, below)
    expect(box.scrollTop).toBe(1500)
  })

  it('sets the place at once for a reader who asked for reduced motion', () => {
    window.matchMedia = ((query: string) =>
      ({
        matches: query === '(prefers-reduced-motion: reduce)',
        media: query,
        onchange: null,
        addListener: () => {},
        removeListener: () => {},
        addEventListener: () => {},
        removeEventListener: () => {},
        dispatchEvent: () => false,
      }) as unknown as MediaQueryList) as typeof window.matchMedia
    const box = scroller(300, 2000, 500)
    const element = document.createElement('article')
    place(box, 0, 500)
    place(element, 700)

    intoView(box, element)

    expect(box.scrollTop).toBe(1000)
  })
})

describe('the way back to the bottom', () => {
  it('glides there when the window allows motion', () => {
    const box = document.createElement('section')
    const scroll = vi.fn()
    box.scrollTo = scroll

    glide(box, 400)

    expect(scroll).toHaveBeenCalledWith({ top: 400, behavior: 'smooth' })
  })

  it('sets the place at once when no smooth scroll exists', () => {
    const box = document.createElement('section')

    glide(box, 400)

    expect(box.scrollTop).toBe(400)
  })
})

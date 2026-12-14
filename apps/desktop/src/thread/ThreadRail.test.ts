// The rail of the messages the user sent (thread-navigation T3, S2, S3, S5): one
// tick per index entry, placed in the session's own scale, the ticks of the
// visible band emphasised, the latest one marked, a tooltip on hover AND focus
// that is the tick's accessible description, and one tab stop that the arrows
// walk. The jump itself is the thread's (this file only pins what the rail asks
// for).
//
// jsdom lays nothing out, so the lane's height is a prop here and the geometry
// rule is pinned next door (`rail-geometry.test.ts`).

import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type { UserIndexEntryView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import ThreadRail from './ThreadRail.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** One entry: the id the jump takes back, its first line and its row. */
function entry(id: string, first: string, row: number): UserIndexEntryView {
  return { id, first_line: first, row }
}

/** Three messages a quarter, half and all the way down a 21-row session. */
const ENTRIES = [entry('m1', 'the first one', 0), entry('m2', 'the second one', 5), entry('m3', 'the third one', 20)]

/** Draws the rail over those entries, in a 320 px lane. */
function draw(over: Record<string, unknown> = {}): void {
  render(ThreadRail, {
    props: {
      entries: ENTRIES,
      rows: 21,
      height: 320,
      onjump: () => {},
      ...over,
    },
  })
}

/** The rail itself, by the name it carries. */
function rail(name = 'Messages you sent'): HTMLElement {
  return screen.getByRole('navigation', { name })
}

/** The ticks, in the order the entries arrived. */
function ticks(name = 'Messages you sent'): HTMLElement[] {
  return within(rail(name)).getAllByRole('button')
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setLanguage('en')
})

afterEach(cleanup)

describe('the ticks', () => {
  it('draws one tick per message the user sent, named by its place', () => {
    draw()

    expect(ticks()).toHaveLength(3)
    expect(ticks()[0].getAttribute('aria-label')).toBe('Go to message 1 of 3')
    expect(ticks()[2].getAttribute('aria-label')).toBe('Go to message 3 of 3')
  })

  it('places each tick by its row in the session, not by the loaded pixels', () => {
    draw()

    expect(ticks().map((tick) => tick.style.top)).toEqual(['0px', '78px', '310px'])
  })

  it('marks the latest message the user sent', () => {
    draw()

    expect(ticks()[2].classList.contains('is-last')).toBe(true)
    expect(ticks()[0].classList.contains('is-last')).toBe(false)
  })

  it('emphasises the ticks of the messages on screen', () => {
    draw({ band: { lo: 0, hi: 5 } })

    expect(ticks()[0].classList.contains('in-band')).toBe(true)
    expect(ticks()[1].classList.contains('in-band')).toBe(true)
    expect(ticks()[2].classList.contains('in-band')).toBe(false)
  })

  it('emphasises nothing while no user message is on screen', () => {
    draw({ band: null })

    expect(ticks().some((tick) => tick.classList.contains('in-band'))).toBe(false)
  })

  it('tints the tick whose history is on its way', () => {
    draw({ pending: 'm2' })

    expect(ticks()[1].classList.contains('is-waiting')).toBe(true)
    expect(ticks()[0].classList.contains('is-waiting')).toBe(false)
  })

  it('names itself in Spanish too', () => {
    setLanguage('es')
    draw()

    expect(rail('Mensajes que enviaste')).toBeTruthy()
    expect(ticks('Mensajes que enviaste')[1].getAttribute('aria-label')).toBe('Ir al mensaje 2 de 3')
  })
})

describe('the tooltip', () => {
  it('is the tick`s accessible description, and holds the first line', async () => {
    draw()
    const tip = screen.getByRole('tooltip')

    expect(tip.id).not.toBe('')
    expect(ticks()[1].getAttribute('aria-describedby')).toBe(tip.id)

    await fireEvent.mouseEnter(ticks()[1])

    expect(tip.textContent).toBe('the second one')
    expect(tip.classList.contains('on')).toBe(true)
  })

  it('opens on keyboard focus and closes when the tick is left', async () => {
    draw()
    const tip = screen.getByRole('tooltip')

    await fireEvent.focus(ticks()[0])
    expect(tip.textContent).toBe('the first one')
    expect(tip.classList.contains('on')).toBe(true)

    await fireEvent.blur(ticks()[0])
    expect(tip.classList.contains('on')).toBe(false)
  })

  it('closes when the pointer leaves the tick', async () => {
    draw()
    const tip = screen.getByRole('tooltip')

    await fireEvent.mouseEnter(ticks()[2])
    await fireEvent.mouseLeave(ticks()[2])

    expect(tip.classList.contains('on')).toBe(false)
  })
})

describe('activating a tick', () => {
  it('asks for that message once, with the entry it belongs to', async () => {
    const onjump = vi.fn()
    draw({ onjump })

    await fireEvent.click(ticks()[1])

    expect(onjump).toHaveBeenCalledWith(ENTRIES[1])
  })
})

// The 10 px targets can no longer fit between tight ticks, so the pointer hits the
// LANE and the nearest tick by y answers (S4). dom-env reports every box 10 px
// down from the window, so the lane's own top is 10: clientY 100 is y 90 in it.
const LANE_TOP = 10

describe('the pointer, on the lane rather than on one target', () => {
  it('opens the nearest tick`s line', async () => {
    draw()
    const tip = screen.getByRole('tooltip')

    // The three bars are at y 5, 83 and 315: 90 is nearest the second.
    await fireEvent.mouseMove(rail(), { clientY: LANE_TOP + 90 })

    expect(tip.textContent).toBe('the second one')
    expect(tip.classList.contains('on')).toBe(true)
  })

  it('resolves ticks whose targets overlap by their own y', async () => {
    draw({
      entries: [entry('c1', 'the first of the cluster', 0), entry('c2', 'the second of the cluster', 1), entry('c3', 'the third of the cluster', 2)],
      rows: 1000,
      height: 100,
    })
    const tip = screen.getByRole('tooltip')

    // The cluster sits at y 0, 3 and 6, its bars at 5, 8 and 11.
    await fireEvent.mouseMove(rail(), { clientY: LANE_TOP + 11 })
    expect(tip.textContent).toBe('the third of the cluster')

    await fireEvent.mouseMove(rail(), { clientY: LANE_TOP + 5 })
    expect(tip.textContent).toBe('the first of the cluster')
  })

  it('jumps to the nearest tick when the lane is clicked', async () => {
    const onjump = vi.fn()
    draw({ onjump })

    await fireEvent.click(rail(), { clientY: LANE_TOP + 90 })

    expect(onjump).toHaveBeenCalledTimes(1)
    expect(onjump).toHaveBeenCalledWith(ENTRIES[1])
  })

  it('closes the bubble when the pointer leaves the lane', async () => {
    draw()
    const tip = screen.getByRole('tooltip')

    await fireEvent.mouseMove(rail(), { clientY: LANE_TOP + 90 })
    await fireEvent.mouseLeave(rail())

    expect(tip.classList.contains('on')).toBe(false)
  })
})

describe('the keyboard', () => {
  it('is ONE tab stop, on the latest message', () => {
    draw()
    const stops = ticks().filter((tick) => tick.tabIndex === 0)

    expect(stops).toHaveLength(1)
    expect(stops[0]).toBe(ticks()[2])
  })

  it('moves between ticks with the arrows, taking the tab stop along', async () => {
    draw()

    await fireEvent.keyDown(ticks()[2], { key: 'ArrowUp' })
    expect(ticks()[1].tabIndex).toBe(0)
    expect(document.activeElement).toBe(ticks()[1])

    await fireEvent.keyDown(ticks()[1], { key: 'ArrowDown' })
    expect(ticks()[2].tabIndex).toBe(0)

    await fireEvent.keyDown(ticks()[2], { key: 'Home' })
    expect(ticks()[0].tabIndex).toBe(0)

    await fireEvent.keyDown(ticks()[0], { key: 'End' })
    expect(ticks()[2].tabIndex).toBe(0)
  })

  it('takes the focus without letting the browser scroll anything', async () => {
    // A moving focus is a scroll request too: an unfocused tick outside the
    // window would carry the whole frame with it, so the step never asks.
    const focus = vi.spyOn(HTMLElement.prototype, 'focus')
    draw()

    try {
      await fireEvent.keyDown(ticks()[2], { key: 'ArrowUp' })

      expect(focus).toHaveBeenCalledWith({ preventScroll: true })
    } finally {
      focus.mockRestore()
    }
  })

  it('never walks past either end', async () => {
    draw()

    await fireEvent.keyDown(ticks()[2], { key: 'ArrowDown' })
    expect(ticks()[2].tabIndex).toBe(0)

    await fireEvent.keyDown(ticks()[0], { key: 'ArrowUp' })
    expect(ticks()[0].tabIndex).toBe(0)
  })

  it('jumps on Enter and on Space', async () => {
    const onjump = vi.fn()
    draw({ onjump })

    await fireEvent.keyDown(ticks()[0], { key: 'Enter' })
    await fireEvent.keyDown(ticks()[2], { key: ' ' })

    expect(onjump).toHaveBeenNthCalledWith(1, ENTRIES[0])
    expect(onjump).toHaveBeenNthCalledWith(2, ENTRIES[2])
  })

  it('leaves the rail on Escape', async () => {
    draw()
    ticks()[2].focus()

    await fireEvent.keyDown(ticks()[2], { key: 'Escape' })

    expect(ticks().some((tick) => tick === document.activeElement)).toBe(false)
  })
})

describe('the wheel over the lane', () => {
  it('is the thread`s, so the edge of the rail still scrolls', async () => {
    const onwheel = vi.fn()
    draw({ onwheel })

    await fireEvent.wheel(rail(), { deltaY: 120, deltaMode: 0 })

    expect(onwheel).toHaveBeenCalledWith(120)
  })

  it('leaves a line-mode wheel to the browser', async () => {
    const onwheel = vi.fn()
    draw({ onwheel })

    await fireEvent.wheel(rail(), { deltaY: 3, deltaMode: 1 })

    expect(onwheel).not.toHaveBeenCalled()
  })
})

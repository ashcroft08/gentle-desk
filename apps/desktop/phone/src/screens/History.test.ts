// The history, on its own screen (phone-sessions S1, S8; artboard A2-A5): the rows
// of the stored sessions, the foot that says how much of the list is drawn, the
// skeleton and the empty state, and the return that puts the reader back where
// they were.
//
// A row is drawn with the app's own values: the title the sidebar cut, the
// workspace LABEL and the message count, and the age the inbox cards already read.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { savedRow, savedView } from '../../../src/test-support/phone'
import { phoneCopy } from '../copy'
import History from './History.svelte'

const ES = phoneCopy('es')
const EN = phoneCopy('en')

const ROWS = [
  savedRow('a', { title: 'Fix the sidebar mark', workspace: 'gentle-desk', message_count: 41 }),
  savedRow('b', { title: 'Diagnose stremio streaming', workspace: 'kuska_soft_web', message_count: 12 }),
]

afterEach(cleanup)

describe('the list of the history', () => {
  it('draws one row per saved session: its title, its workspace label and its count', () => {
    render(History, { saved: savedView(ROWS), language: 'es', copy: ES, onOpen: () => {} })

    expect(screen.getByText('Fix the sidebar mark')).toBeTruthy()
    // The LABEL and the count, never a path: the phone never receives one (S3).
    expect(screen.getByText('gentle-desk \u00b7 41 mensajes')).toBeTruthy()
    expect(screen.getByText('kuska_soft_web \u00b7 12 mensajes')).toBeTruthy()
    // The age is the inbox cards' own rule (`format.agoIn`), so both rows read it.
    expect(screen.getAllByText('3 d')).toHaveLength(2)
  })

  it('marks every row with the history glyph, and never with a chat state', () => {
    render(History, { saved: savedView(ROWS), language: 'es', copy: ES, onOpen: () => {} })

    expect(document.querySelectorAll('.pwa-hist')).toHaveLength(ROWS.length)
    // A stored session is not an open chat: no mark of the inbox is drawn.
    expect(screen.queryAllByRole('img')).toEqual([])
  })

  it('says how much of a bounded list is drawn, with the real total beside it', () => {
    const many = Array.from({ length: 50 }, (_unused, index) => savedRow(`r${index}`))
    render(History, { saved: savedView(many, { total: 187 }), language: 'es', copy: ES, onOpen: () => {} })

    expect(screen.getByText('50 de 187, las más recientes')).toBeTruthy()
  })

  it("names the workspace a filtered list was narrowed to, and ITS total", () => {
    // S8: filtering 187 to 64 must never say 187 - the count is the filter's own.
    const many = Array.from({ length: 50 }, (_unused, index) => savedRow(`r${index}`))
    render(History, {
      saved: savedView(many, { total: 64 }),
      label: 'gentle-desk',
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByText('50 de 64, las más recientes de gentle-desk')).toBeTruthy()
  })

  it('says nothing about a bound it did not hit', () => {
    render(History, { saved: savedView(ROWS), language: 'es', copy: ES, onOpen: () => {} })

    expect(screen.queryByText(/las más recientes/)).toBeNull()
  })

  it('opens the row that was tapped, and nothing else', async () => {
    const onOpen = vi.fn()
    render(History, { saved: savedView(ROWS), language: 'es', copy: ES, onOpen })

    await fireEvent.click(screen.getByText('Diagnose stremio streaming'))

    expect(onOpen).toHaveBeenCalledTimes(1)
    expect(onOpen.mock.calls[0][0]).toMatchObject({ id: 'b' })
  })

  it('writes the same rows in English', () => {
    render(History, { saved: savedView(ROWS), language: 'en', copy: EN, onOpen: () => {} })

    expect(screen.getByText('gentle-desk \u00b7 41 messages')).toBeTruthy()
  })
})

describe('what the screen says when there is nothing to draw', () => {
  it('keeps its shape while the list is on its way', () => {
    render(History, { saved: null, language: 'es', copy: ES, onOpen: () => {} })

    // One live region for a reader, and stable space (the skeleton) for the eye.
    expect(screen.getByRole('status').textContent).toBe('Cargando el historial…')
    expect(document.querySelectorAll('.pwa-skrow').length).toBeGreaterThan(0)
    expect(screen.queryAllByRole('button')).toEqual([])
  })

  it('says the history is empty instead of drawing nothing', () => {
    render(History, { saved: savedView([]), language: 'es', copy: ES, onOpen: () => {} })

    expect(screen.getByText('Todavía no hay conversaciones en el historial')).toBeTruthy()
    expect(document.querySelectorAll('.pwa-skrow')).toHaveLength(0)
  })
})

// S8's return: coming back from a session must put the reader where they were - the
// same scroll position, and the focus on the row they opened.
describe('coming back to the list', () => {
  it('gives the scroll box back its position', () => {
    const view = render(History, {
      saved: savedView(ROWS),
      language: 'es',
      copy: ES,
      scrollTop: 240,
      onOpen: () => {},
    })

    expect(view.container.querySelector('.pwa-hists')?.scrollTop).toBe(240)
  })

  it('puts the focus on the row that was opened', async () => {
    render(History, {
      saved: savedView(ROWS),
      language: 'es',
      copy: ES,
      focusRow: 'b',
      onOpen: () => {},
    })
    await tick()
    await tick()

    expect(document.activeElement?.getAttribute('data-row')).toBe('b')
  })

  it('reports the position it is left at, so the shell can remember it', async () => {
    const onScroll = vi.fn()
    const view = render(History, {
      saved: savedView(ROWS),
      language: 'es',
      copy: ES,
      onScroll,
      onOpen: () => {},
    })

    const box = view.container.querySelector('.pwa-hists') as HTMLElement
    box.scrollTop = 120
    await fireEvent.scroll(box)

    expect(onScroll).toHaveBeenCalledWith(120)
  })
})

// The chat row's actions menu, as the user reads it (design fix, T3): the button
// and the timestamp never print over each other, the menu opens inside the
// sidebar instead of being cut by its edge, and every label lands on one whole
// line of a real card.
//
// The geometry itself is the browser's, so the two things a test CAN pin down are
// pinned: where the floating layer puts the menu (outside the scrolling tree, so
// no scroll box can clip it, right-aligned below its button), and the stylesheet
// rules the card, the hit areas and the timestamp's step-aside are drawn with.
// The stylesheet comes in as `?raw` text, which Vitest turns into an EMPTY module
// unless `test.css.include` lists it (vitest.config.ts does): the first stylesheet
// test below fails on an empty one, so an unlisted file cannot pass silently.
//
// The copy item's own confirmation is pinned here too (0.9.4 follow-up): choosing
// "Copy file path" leaves "✓ Copied" in the item it was chosen from while the menu
// stays up, the shared feedback timer ends the word and closes the menu with it, a
// refused clipboard says so instead of the copy's word, the text written is still
// the session id, and the Spanish run says "Copiado".
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { APP_CSS } from '../styles/sheet'
import { COPY_FEEDBACK_MS } from '../copy-feedback/copy'
import { setLanguage } from '../i18n/language.svelte'
import { installClipboard } from '../test-support/clipboard'
import { resetTauriMock, viewState, workspaceRow, chatRow } from '../test-support/tauri-mock'
import { rowOf, serveSidebar } from '../test-support/sidebar'
import Sidebar from './Sidebar.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const TITLE = 'First chat'
const SESSION = 'C:\\pi\\sessions\\--dev-gentle-desk--\\2026_s1.jsonl'

/** The row's own words, in each language: the trigger, the menu and the copy item. */
const NAMES = {
  en: { actions: `Chat actions for ${TITLE}`, copyPath: 'Copy file path' },
  es: { actions: `Acciones del chat: ${TITLE}`, copyPath: 'Copiar ruta del archivo' },
} as const

/** One element's text whole, whatever the template's whitespace. */
function said(element: HTMLElement): string {
  return (element.textContent ?? '').replace(/\s+/g, ' ').trim()
}

/** What the row's live region says: the word a screen reader hears. */
function rowSaid(): string {
  const row = rowOf(TITLE).parentElement
  if (row === null) throw new Error('the chat row has no container')
  return said(within(row).getByRole('status'))
}

/** One rule's text, by the first declaration block that follows `selector` at the
    start of a line (so a mention inside a comment never matches). */
function rule(selector: string): string {
  const at = APP_CSS.indexOf(`\n${selector}`)
  if (at < 0) throw new Error(`no rule mentions ${selector}`)
  const end = APP_CSS.indexOf('}', at)
  return APP_CSS.slice(at, end)
}

/** A `padding-right: 44px`-shaped declaration as its number of pixels. */
function pixels(body: string, property: string): number {
  const found = new RegExp(`${property}:\\s*(\\d+)px`).exec(body)
  if (found === null) throw new Error(`no ${property} in ${body}`)
  return Number(found[1])
}

afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

beforeEach(() => {
  resetTauriMock()
})

/** One workspace with one chat, its actions menu opened the way the user opens it. */
async function openRowMenu(language: 'en' | 'es' = 'en'): Promise<HTMLElement> {
  serveSidebar({
    view: viewState({ total_sessions: 1 }),
    rows: [workspaceRow('gentle-desk'), chatRow(SESSION, { title: TITLE })],
    total: 2,
  })
  setLanguage(language)
  render(Sidebar)
  const trigger = await screen.findByRole('button', { name: NAMES[language].actions })
  await fireEvent.click(trigger)
  return await screen.findByRole('menu', { name: NAMES[language].actions })
}

describe("The chat row's actions menu", () => {
  it('renders in the floating layer, outside the scrolling tree', async () => {
    const menu = await openRowMenu()

    // A scroll box that held the menu would cut it at its own edge.
    expect(menu.closest('.tree')).toBeNull()
    expect(menu.closest('nav')).toBeNull()
  })

  it('opens below its button and right-aligned to it, so it stays inside the sidebar', async () => {
    const menu = await openRowMenu()

    expect(menu.getAttribute('data-side')).toBe('bottom')
    expect(menu.getAttribute('data-align')).toBe('end')
    expect(menu.classList.contains('chat-menu')).toBe(true)
  })

  it('draws every label whole, one menu item per action', async () => {
    const menu = await openRowMenu()

    const items = within(menu).getAllByRole('menuitem')
    expect(items.map((item) => item.textContent?.trim())).toEqual([
      'Rename',
      'Copy file path',
      'Close chat',
      'Delete',
    ])
  })

  it('copies the chat\u2019s own session path, never printing it in a dialog (S3)', async () => {
    const written: string[] = []
    Object.defineProperty(navigator, 'clipboard', {
      value: {
        writeText: (text: string) => {
          written.push(text)
          return Promise.resolve()
        },
      },
      configurable: true,
    })
    const menu = await openRowMenu()

    await fireEvent.click(within(menu).getByRole('menuitem', { name: 'Copy file path' }))

    expect(written).toEqual([SESSION])
  })
})

describe("the chat row's copy confirmation", () => {
  it('says the copy landed in the item it was chosen from, and closes the menu with the word', async () => {
    const clipboard = installClipboard()
    const menu = await openRowMenu()
    vi.useFakeTimers()
    const item = within(menu).getByRole('menuitem', { name: 'Copy file path' })

    await fireEvent.click(item)

    // The very session id, as before; the item becomes its own word.
    expect(clipboard.written).toEqual([SESSION])
    expect(within(menu).getByRole('menuitem', { name: 'Copy file path' })).toBe(item)
    expect(said(item)).toBe('\u2713 Copied')
    // The word is also what a reader hears, from the row's polite live region.
    expect(rowSaid()).toBe('Copied')
    // The menu the copy was chosen from stays up: a word inside a closed menu is nobody's.
    expect(screen.queryByRole('menu', { name: NAMES.en.actions })).toBe(menu)

    await vi.advanceTimersByTimeAsync(COPY_FEEDBACK_MS - 1)
    expect(said(item)).toBe('\u2713 Copied')

    // The word ends on the shared timer, and the menu closes in that same tick.
    await vi.advanceTimersByTimeAsync(1)
    expect(screen.getByRole('menu', { name: NAMES.en.actions }).getAttribute('data-state')).toBe(
      'closed',
    )
    // One exit frame later (the one the browser measures) the card is gone.
    await vi.advanceTimersByTimeAsync(20)
    expect(screen.queryByRole('menu', { name: NAMES.en.actions })).toBeNull()
  })

  it('says a refused copy in the same place, never the copy\u2019s word', async () => {
    const clipboard = installClipboard()
    clipboard.refuse()
    const menu = await openRowMenu()
    vi.useFakeTimers()
    const item = within(menu).getByRole('menuitem', { name: 'Copy file path' })

    await fireEvent.click(item)

    expect(clipboard.written).toEqual([])
    expect(said(item)).toBe("Couldn't copy")
    expect(said(item)).not.toContain('Copied')
    expect(rowSaid()).toBe("Couldn't copy")

    await vi.advanceTimersByTimeAsync(COPY_FEEDBACK_MS)
    expect(screen.getByRole('menu', { name: NAMES.en.actions }).getAttribute('data-state')).toBe(
      'closed',
    )
    await vi.advanceTimersByTimeAsync(20)
    expect(screen.queryByRole('menu', { name: NAMES.en.actions })).toBeNull()
  })

  it('says the Spanish word too', async () => {
    installClipboard()
    const menu = await openRowMenu('es')
    vi.useFakeTimers()
    const item = within(menu).getByRole('menuitem', { name: NAMES.es.copyPath })

    await fireEvent.click(item)

    expect(said(item)).toBe('\u2713 Copiado')
    expect(rowSaid()).toBe('Copiado')
  })
})

describe('The stylesheet rules that keep the row and its menu readable', () => {
  it('reads the real stylesheet, never an empty module', () => {
    expect(APP_CSS.length).toBeGreaterThan(500)
  })

  it('reserves the actions slot, and fades the timestamp out of it', () => {
    // The button is 32px wide and sits 6px from the row's edge: the row's padding
    // must leave at least its whole footprint, so the two cannot print together.
    expect(pixels(rule('.frow .row.chat'), 'padding-right')).toBeGreaterThanOrEqual(38)
    expect(rule('.row .ago')).toContain('transition: opacity')
    expect(rule('.frow.chat-row:hover .ago')).toContain('opacity: 0')
    expect(rule('.frow.chat-row:focus-within .ago')).toContain('opacity: 0')
    expect(rule('.frow.chat-row.menu-open .ago')).toContain('opacity: 0')
    // The icon keeps its own slot while the menu it opened is still up.
    expect(rule('.frow.chat-row.menu-open .nc')).toContain('opacity: 1')
  })

  it('draws the menu as a card with a hit area per item', () => {
    const card = rule('.menu')
    expect(card).toContain('background: var(--surface)')
    expect(card).toContain('border-radius: 12px')
    expect(card).toContain('box-shadow: var(--shadow)')
    expect(pixels(card, 'padding')).toBeGreaterThanOrEqual(6)

    const item = rule(".menu [role='menuitem']")
    expect(item).toContain('width: 100%')
    expect(item).toContain('border-radius: 8px')
    expect(item).toContain('white-space: nowrap')
    expect(pixels(item, 'padding')).toBeGreaterThanOrEqual(6)
  })

  it('keeps a chat row menu inside the sidebar it opens in', () => {
    // The sidebar follows its stored width (`grid-template-columns: var(--sidebar-w, 280px) minmax(0, 1fr)`),
    // and the card leaves a margin on both sides of it, so no label can be cut by its edge.
    expect(rule('.app')).toContain('grid-template-columns: var(--sidebar-w, 280px) minmax(0, 1fr)')
    expect(rule('.chat-menu')).toContain('max-width: calc(var(--sidebar-w, 280px) - 24px)')
  })
})

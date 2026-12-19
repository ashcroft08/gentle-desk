// ONE cell of an agent row, as the artboard's state 3 draws it (profiles-editor
// T4, `data-go="edit"`): the value is a button, and the button opens a picker that
// lists the choices the cell may hold. What is pinned here:
//
// - the cell shows the stored value, or the word for "no value" when it holds none;
// - the picker is CLOSED until the cell is clicked, so a row of them draws no
//   content that a test or a reader would mistake for the page's own text;
// - picking a choice answers `onPick` with that choice's value, and clearing
//   answers `onClear` - the cell never writes a value itself;
// - a disabled cell (a save in flight) opens nothing and picks nothing;
// - Escape closes the picker, which is the one keyboard rule a popover owes.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import AgentRoutePicker from './AgentRoutePicker.svelte'
import SOURCE from './AgentRoutePicker.svelte?raw'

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

/** Fixtures this file put around a cell, removed whatever a test did. */
const scratch: HTMLElement[] = []

/** jsdom's own measurement, put back after every stubbed test. */
const NATIVE = HTMLElement.prototype.getBoundingClientRect

/**
 * A column that scrolls sideways - the profile's own body - and the boxes of one
 * open picker, since jsdom lays nothing out: the column `edge` px wide with the
 * cell at `left` and the panel `width` px wide.
 */
function column(edge: number, left: number, width = 300): HTMLElement {
  const column = document.createElement('div')
  column.style.overflowX = 'auto'
  document.body.appendChild(column)
  scratch.push(column)
  HTMLElement.prototype.getBoundingClientRect = function rect(this: HTMLElement): DOMRect {
    if (this === column) return new DOMRect(0, 0, edge, 800)
    if (this.classList.contains('cell')) return new DOMRect(left, 0, 60, 20)
    if (this.classList.contains('route-pop')) return new DOMRect(0, 0, width, 200)
    return new DOMRect(0, 0, 0, 0)
  }
  return column
}

afterEach(() => {
  cleanup()
  for (const node of scratch.splice(0)) node.remove()
  HTMLElement.prototype.getBoundingClientRect = NATIVE
})

/**
 * A column that scrolls vertically, with a cell at `top` in it and a panel of
 * `panelHeight` px that would open under the cell - jsdom lays nothing out.
 */
function columnBand(bottom: number, top: number, panelHeight: number): HTMLElement {
  const column = document.createElement('div')
  column.style.overflowX = 'auto'
  column.style.overflowY = 'auto'
  document.body.appendChild(column)
  scratch.push(column)
  HTMLElement.prototype.getBoundingClientRect = function rect(this: HTMLElement): DOMRect {
    if (this === column) return new DOMRect(0, 0, 800, bottom)
    if (this.classList.contains('cell')) return new DOMRect(100, top, 60, 20)
    if (this.classList.contains('route-pop')) return new DOMRect(0, 0, 300, panelHeight)
    return new DOMRect(0, 0, 0, 0)
  }
  return column
}

/**
 * The choices one cell offers: the id it stores, the name the chat's own picker
 * draws for it, and the provider beside it.
 */
const CHOICES = [
  { value: 'anthropic/claude-haiku-4-5', label: 'Claude Haiku 4.5', hint: 'anthropic' },
  { value: 'openai/gpt-5-codex', label: 'GPT-5 Codex', hint: 'openai' },
]

/** One cell, drawn with the words a test can name. */
function draw(over: Record<string, unknown> = {}, target?: HTMLElement) {
  const onPick = vi.fn()
  const onClear = vi.fn()
  const view = render(AgentRoutePicker, {
    props: {
      label: 'Model of orchestrator',
      value: 'anthropic/claude-haiku-4-5',
      none: 'none',
      choices: CHOICES,
      empty: 'The model catalog is not available.',
      clearLabel: 'Clear the model',
      onPick,
      onClear,
      ...over,
    },
    ...(target === undefined ? {} : { target }),
  })
  return { view, onPick, onClear }
}

describe('one agent cell and its picker', () => {
  it('draws the stored value on a button that says which cell it is', () => {
    draw()

    const cell = screen.getByRole('button', { name: 'Model of orchestrator' })
    expect(cell.textContent).toContain('Claude Haiku 4.5')
    // The id the cell stores is one hover away, so it stays discoverable.
    expect(cell.getAttribute('title')).toBe('anthropic/claude-haiku-4-5')
    expect(cell.getAttribute('aria-expanded')).toBe('false')
    expect(screen.queryByRole('listbox')).toBeNull()
  })

  it('draws the catalog name for a stored id, and the stored id when the catalog lacks it', () => {
    draw()
    expect(screen.getByRole('button', { name: 'Model of orchestrator' }).textContent).toContain(
      'Claude Haiku 4.5',
    )

    cleanup()
    // A provider whose auth did not resolve keeps its row: the id is drawn as it
    // is stored, never blank and never guessed.
    draw({ value: 'ghost/unknown-model' })
    const cell = screen.getByRole('button', { name: 'Model of orchestrator' })
    expect(cell.textContent).toContain('ghost/unknown-model')
    expect(cell.getAttribute('title')).toBe('ghost/unknown-model')
  })

  it('says "none" for a cell that holds no value', () => {
    draw({ value: '' })

    expect(screen.getByRole('button', { name: 'Model of orchestrator' }).textContent).toContain(
      'none',
    )
  })

  it('opens the choices on the click and picks one', async () => {
    const { onPick } = draw()

    await fireEvent.click(screen.getByRole('button', { name: 'Model of orchestrator' }))

    expect(screen.getByRole('button', { name: 'Model of orchestrator' }).getAttribute('aria-expanded')).toBe(
      'true',
    )
    const list = screen.getByRole('listbox')
    // Each option draws the catalog's NAME with its provider as the hint, the way
    // the composer's chip does, and not the raw id.
    expect(list.textContent).toContain('GPT-5 Codex')
    expect(list.textContent).toContain('openai')
    expect(list.textContent).not.toContain('gpt-5-codex')
    // The chosen one is marked, so a reader can tell where the row stands.
    const options = screen.getAllByRole('option')
    expect(options[0].getAttribute('aria-selected')).toBe('true')
    expect(options[1].getAttribute('aria-selected')).toBe('false')

    await fireEvent.click(screen.getByRole('option', { name: /GPT-5 Codex/ }))

    expect(onPick).toHaveBeenCalledWith('openai/gpt-5-codex')
    expect(screen.queryByRole('listbox')).toBeNull()
  })

  it('offers the way to clear the cell', async () => {
    const { onClear } = draw()

    await fireEvent.click(screen.getByRole('button', { name: 'Model of orchestrator' }))
    await fireEvent.click(screen.getByRole('button', { name: 'Clear the model' }))

    expect(onClear).toHaveBeenCalledTimes(1)
    expect(screen.queryByRole('listbox')).toBeNull()
  })

  it('closes on Escape', async () => {
    draw()
    const cell = screen.getByRole('button', { name: 'Model of orchestrator' })

    await fireEvent.click(cell)
    expect(screen.getByRole('listbox')).toBeTruthy()

    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(screen.queryByRole('listbox')).toBeNull()
    expect(cell.getAttribute('aria-expanded')).toBe('false')
  })

  it('says so when the catalog offered no choice at all', async () => {
    draw({ choices: [] })

    await fireEvent.click(screen.getByRole('button', { name: 'Model of orchestrator' }))

    expect(screen.queryByRole('listbox')).toBeTruthy()
    expect(screen.getByText('The model catalog is not available.')).toBeTruthy()
    // Clearing stays possible: a cell the user can empty is never a dead end.
    expect(screen.getByRole('button', { name: 'Clear the model' })).toBeTruthy()
  })

  it('opens nothing while a save is in flight', async () => {
    const { onPick } = draw({ disabled: true })
    const cell = screen.getByRole('button', { name: 'Model of orchestrator' })

    expect(cell.hasAttribute('disabled')).toBe(true)
    await fireEvent.click(cell)

    expect(screen.queryByRole('listbox')).toBeNull()
    expect(onPick).not.toHaveBeenCalled()
  })
})

// THE WIDTH A CELL ASKS FOR (the maintainer's horizontal scrollbar in Profile):
// the picker is a `width: 100%` button whose value never wraps, so on its own it
// asks for the whole model id - and in the orchestrator's pair of pickers, a flex
// row, that asked-for width was a floor the row could not go under. The card was
// then wider than the column the status panel leaves it.
describe('the width one cell asks for', () => {
  it('lets the cell shrink and grow inside its row, so it takes the room the column gives', () => {
    const cell = rule('.cell')

    expect(cell).toContain('min-width: 0')
    expect(cell).toContain('flex: 1 1 auto')
    expect(rule('.field')).toContain('width: 100%')
    expect(rule('.field')).toContain('min-width: 0')
    expect(rule('.v')).toContain('min-width: 0')
    expect(rule('.v')).toContain('text-overflow: ellipsis')
  })

  // The panel is `min-width: 260px` and opens under the cell: in the table's last
  // column it reached past the card and the profile's scroller drew a bar.
  it('hangs the panel from the cell`s right edge when it would pass the column', () => {
    const ended = rule('.route-pop.end')

    expect(ended).toContain('right: 0')
    expect(ended).toContain('left: auto')
  })

  it('flips the panel at the column`s edge even though the window has room', async () => {
    // 500 is the column's right edge; the cell starts at 400 and the panel is 300
    // wide, so 700 would land past the column while staying inside the window.
    const scroller = column(500, 400)

    draw({}, scroller)
    await fireEvent.click(screen.getByRole('button', { name: 'Model of orchestrator' }))
    await tick()

    expect(document.querySelector('.route-pop')?.classList.contains('end')).toBe(true)
    expect(400 + 300).toBeLessThan(window.innerWidth)
  })

  it('keeps the panel under the cell`s left edge while the column has room', async () => {
    const scroller = column(2000, 100)

    draw({}, scroller)
    await fireEvent.click(screen.getByRole('button', { name: 'Model of orchestrator' }))
    await tick()

    expect(document.querySelector('.route-pop')?.classList.contains('end')).toBe(false)
  })
})

// THE HEIGHT A CELL ASKS FOR (the maintainer's vertical scroll in Profile): the
// picker opens under its cell inside the profile's own scroller, so on the last
// rows its panel dropped below the visible column and the modal grew a scroll.
describe('the height a cell asks for', () => {
  it('opens the panel above the cell when there is no room below', async () => {
    const scroller = columnBand(640, 560, 280)

    draw({}, scroller)
    await fireEvent.click(screen.getByRole('button', { name: 'Model of orchestrator' }))
    await tick()

    expect(document.querySelector('.route-pop')?.classList.contains('up')).toBe(true)
  })

  it('keeps the panel below the cell while the column has room under it', async () => {
    const scroller = columnBand(640, 40, 280)

    draw({}, scroller)
    await fireEvent.click(screen.getByRole('button', { name: 'Model of orchestrator' }))
    await tick()

    expect(document.querySelector('.route-pop')?.classList.contains('up')).toBe(false)
  })

  it('anchors the flipped panel to the cell`s top edge', () => {
    const up = rule('.route-pop.up')

    expect(up).toContain('bottom: calc(100% + 4px)')
    expect(up).toContain('top: auto')
  })
})

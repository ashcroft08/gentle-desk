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
import AgentRoutePicker from './AgentRoutePicker.svelte'

afterEach(cleanup)

/** The choices one cell offers: the catalog's model ids, as the chip spells them. */
const CHOICES = [
  { value: 'anthropic/claude-haiku-4-5', hint: 'anthropic' },
  { value: 'openai/gpt-5-codex', hint: 'openai' },
]

/** One cell, drawn with the words a test can name. */
function draw(over: Record<string, unknown> = {}) {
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
  })
  return { view, onPick, onClear }
}

describe('one agent cell and its picker', () => {
  it('draws the stored value on a button that says which cell it is', () => {
    draw()

    const cell = screen.getByRole('button', { name: 'Model of orchestrator' })
    expect(cell.textContent).toContain('anthropic/claude-haiku-4-5')
    expect(cell.getAttribute('aria-expanded')).toBe('false')
    expect(screen.queryByRole('listbox')).toBeNull()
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
    expect(list.textContent).toContain('openai/gpt-5-codex')
    // The chosen one is marked, so a reader can tell where the row stands.
    const options = screen.getAllByRole('option')
    expect(options[0].getAttribute('aria-selected')).toBe('true')
    expect(options[1].getAttribute('aria-selected')).toBe('false')

    await fireEvent.click(screen.getByRole('option', { name: /openai\/gpt-5-codex/ }))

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

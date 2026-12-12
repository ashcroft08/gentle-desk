// The MODEL picker's search box (profile-management L11 a, artboard 06 state 3):
// the catalog the composer's chip opens is long, so the one cell that opens it
// can be filtered by typing. What is pinned here, one test per rule the ruling
// names:
//
// - the field takes the focus as soon as the picker opens;
// - typing narrows on the model id AND on the provider hint, whatever the case;
// - ArrowDown/ArrowUp move the highlighted row through the FILTERED list and
//   Enter picks that row (the movement CLAMPS at both ends, it does not wrap);
// - Escape closes without picking, a click still picks, Clear still clears;
// - with no match one quiet line says so and Enter does nothing;
// - the THINKING picker draws no field at all: it has seven levels to search.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import AgentRoutePicker from './AgentRoutePicker.svelte'

afterEach(cleanup)

/** The words the tab owns, drawn by the field and by the no-match line. */
const SEARCH = 'Search models...'
const NO_MATCH = 'Nothing matches.'

/**
 * The catalog one model cell offers: the id it stores, the name it draws and the
 * provider beside it, as the composer's chip receives it.
 */
const CATALOG = [
  { value: 'claude-bridge/claude-opus-5-5', label: 'Claude Opus 5.5 1M', hint: 'claude-bridge' },
  { value: 'claude-bridge/claude-sonnet-5-5', label: 'Claude Sonnet 5.5', hint: 'claude-bridge' },
  { value: 'commandcode/glm-5', label: 'GLM 5', hint: 'commandcode' },
  { value: 'deepseek/deepseek-chat', label: 'DeepSeek Chat', hint: 'deepseek' },
  { value: 'openai/gpt-5-codex', label: 'GPT-5 Codex', hint: 'openai' },
]

/** One filterable model cell, drawn with the words a test can name. */
function draw(over: Record<string, unknown> = {}) {
  const onPick = vi.fn()
  const onClear = vi.fn()
  render(AgentRoutePicker, {
    props: {
      label: 'Model of orchestrator',
      value: '',
      none: 'none',
      choices: CATALOG,
      empty: 'The model catalog is not available.',
      clearLabel: 'Clear the model',
      filterable: true,
      searchPlaceholder: SEARCH,
      noMatch: NO_MATCH,
      onPick,
      onClear,
      ...over,
    },
  })
  return { onPick, onClear }
}

/** The cell, as the page draws it. */
function cell(): HTMLElement {
  return screen.getByRole('button', { name: 'Model of orchestrator' })
}

/** Opens the picker and answers the list it drew. */
async function open(over: Record<string, unknown> = {}): Promise<HTMLElement> {
  draw(over)
  await fireEvent.click(cell())
  return screen.getByRole('listbox', { name: 'Model of orchestrator' })
}

/** The field itself. */
function field(): HTMLInputElement {
  return screen.getByPlaceholderText(SEARCH) as HTMLInputElement
}

/** Types into the field the way a user does. */
async function type(text: string): Promise<void> {
  await fireEvent.input(field(), { target: { value: text } })
}

/** The ids the list draws right now. */
function ids(): string[] {
  return screen.queryAllByRole('option').map((option) => option.textContent ?? '')
}

describe('the model picker and its search box', () => {
  it('takes the focus to the field as it opens', async () => {
    await open()

    expect(document.activeElement).toBe(field())
  })

  it('narrows the list on the model id, whatever the case', async () => {
    await open()

    await type('glm')

    expect(ids()).toHaveLength(1)
    expect(ids()[0]).toContain('GLM 5')
  })

  it('finds a model by the name it draws, as the chat`s own picker does', async () => {
    await open()

    await type('opus')
    expect(ids()).toHaveLength(1)
    expect(ids()[0]).toContain('Claude Opus 5.5 1M')

    // The name is matched case-insensitively, exactly like the id.
    await type('DEEPSEEK CHAT')
    expect(ids()).toHaveLength(1)
    expect(ids()[0]).toContain('DeepSeek Chat')
  })

  it('finds it by the id it stores, which is the value the cell keeps', async () => {
    await open()

    await type('sonnet-5-5')
    expect(ids()).toHaveLength(1)
    expect(ids()[0]).toContain('Claude Sonnet 5.5')
  })

  it('narrows the list on the provider hint too', async () => {
    await open()

    await type('deepseek')
    expect(ids()).toHaveLength(1)
    expect(ids()[0]).toContain('DeepSeek Chat')

    await type('COMMANDCODE')
    expect(ids()).toHaveLength(1)
    expect(ids()[0]).toContain('GLM 5')

    // A provider with two models keeps both.
    await type('claude-bridge')
    expect(ids()).toHaveLength(2)
  })

  it('moves the highlighted row through the filtered list and picks it with Enter', async () => {
    const { onPick } = draw()
    await fireEvent.click(cell())
    // `code` keeps the SECOND and the FOURTH choice of the catalog: the row the
    // arrows move to is the one inside the filtered list, not the catalog's.
    await type('code')
    const list = screen.getByRole('listbox', { name: 'Model of orchestrator' })
    expect(ids()).toHaveLength(2)
    expect(list.querySelectorAll('.opt.active')).toHaveLength(1)

    await fireEvent.keyDown(field(), { key: 'ArrowDown' })
    const active = list.querySelectorAll('.opt.active')
    expect(active).toHaveLength(1)
    expect(active[0].textContent).toContain('GPT-5 Codex')

    await fireEvent.keyDown(field(), { key: 'Enter' })

    expect(onPick).toHaveBeenCalledWith('openai/gpt-5-codex')
    expect(screen.queryByRole('listbox')).toBeNull()
  })

  it('moves back up and stops at the first row instead of wrapping', async () => {
    const { onPick } = draw()
    await fireEvent.click(cell())
    await type('code')
    const list = screen.getByRole('listbox', { name: 'Model of orchestrator' })

    await fireEvent.keyDown(field(), { key: 'ArrowUp' })
    expect(list.querySelectorAll('.opt.active')[0].textContent).toContain('GLM 5')

    await fireEvent.keyDown(field(), { key: 'Enter' })
    expect(onPick).toHaveBeenCalledWith('commandcode/glm-5')
  })

  it('closes on Escape without picking anything', async () => {
    const { onPick } = draw()
    await fireEvent.click(cell())
    await type('glm')

    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(screen.queryByRole('listbox')).toBeNull()
    expect(onPick).not.toHaveBeenCalled()
  })

  it('still picks a choice with a click after a search', async () => {
    const { onPick } = draw()
    await fireEvent.click(cell())
    await type('deepseek')

    await fireEvent.click(screen.getByRole('option', { name: /DeepSeek Chat/ }))

    expect(onPick).toHaveBeenCalledWith('deepseek/deepseek-chat')
  })

  it('says so when nothing matches, and Enter does nothing at all', async () => {
    const { onPick } = draw()
    await fireEvent.click(cell())

    await type('zzz')

    expect(screen.queryAllByRole('option')).toHaveLength(0)
    expect(screen.getByText(NO_MATCH)).toBeTruthy()
    // The catalog is there; it is the search that matched nothing, so the line
    // is the search's and not the missing catalog's.
    expect(screen.queryByText('The model catalog is not available.')).toBeNull()

    await fireEvent.keyDown(field(), { key: 'Enter' })

    expect(onPick).not.toHaveBeenCalled()
    // Clearing stays possible: the picker is never a dead end.
    expect(screen.getByRole('button', { name: 'Clear the model' })).toBeTruthy()
  })

  it('keeps the way to clear the cell', async () => {
    const { onClear } = draw()
    await fireEvent.click(cell())
    await type('glm')

    await fireEvent.click(screen.getByRole('button', { name: 'Clear the model' }))

    expect(onClear).toHaveBeenCalledTimes(1)
    expect(screen.queryByRole('listbox')).toBeNull()
  })

  it('draws no field on the thinking picker, which has seven levels to pick', async () => {
    render(AgentRoutePicker, {
      props: {
        label: 'Thinking of orchestrator',
        value: 'high',
        none: 'none',
        choices: [{ value: 'high' }, { value: 'low' }],
        empty: 'The model catalog is not available.',
        clearLabel: 'Clear the thinking',
        onPick: vi.fn(),
        onClear: vi.fn(),
      },
    })

    await fireEvent.click(screen.getByRole('button', { name: 'Thinking of orchestrator' }))
    const list = screen.getByRole('listbox', { name: 'Thinking of orchestrator' })

    expect(within(list).queryByRole('textbox')).toBeNull()
    expect(screen.queryByPlaceholderText(SEARCH)).toBeNull()
    expect(ids()).toHaveLength(2)
  })
})

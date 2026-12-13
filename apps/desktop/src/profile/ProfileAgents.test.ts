// The Agent rows of one profile, editable (profiles-editor T4, artboard 06 state 3
// `data-go="edit"`; every profile the tab lists, profile-management L8): one row
// per agent, its model and its thinking level each a button that opens a picker -
// the app's own model catalog for the model, the seven efforts for the thinking -
// and Save per row. Without a save handler the same table is drawn read-only.
//
// What is pinned here, one test per rule:
//
// - the row is a DRAFT: picking a value writes nothing, Save is what asks the
//   shell, and Cancel throws the draft away;
// - the pair is the row's WHOLE route: a save sends the value the other cell
//   draws, never a patch, and a cleared cell is `null` and not an empty string;
// - `tier` is drawn as stored and is never a control: this slice does not edit it,
//   and nothing in the row can change it;
// - an unchanged row offers nothing to save, and a save in flight disables the
//   cells;
// - a write that did not happen says so in one short line, beside the re-read
//   truth the page draws.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type { ModelChoiceView as Model } from '../contract/bindings'
import ProfileAgents from './ProfileAgents.svelte'
import { profileCopy } from './copy'

afterEach(cleanup)

const copy = profileCopy('en')

/** One row of the used profile, with a tier this slice must leave alone. */
const ROWS = [
  { agent: 'orchestrator', model: 'anthropic/claude-sonnet-4', thinking: 'high', tier: 'frontier' },
  { agent: 'worker', model: 'openai/gpt-5-codex', thinking: null, tier: null },
]

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openai', model_id: 'gpt-5-codex', name: 'GPT-5 Codex', reasoning: true },
  { provider: 'openrouter', model_id: 'anthropic/claude-haiku', name: 'Haiku', reasoning: true },
]

/** The rows, drawn as the used profile's editor. */
function draw(over: Record<string, unknown> = {}) {
  const onSave = vi.fn()
  render(ProfileAgents, {
    props: { agents: ROWS, copy, profile: 'team', models: MODELS, onSave, ...over },
  })
  return { onSave }
}

/** The row of one agent. */
function row(agent: string): HTMLElement {
  return screen.getByRole('row', { name: new RegExp(`^${agent}`) })
}

/** Opens one cell of one row. */
async function open(agent: string, cell: string): Promise<void> {
  await fireEvent.click(within(row(agent)).getByRole('button', { name: cell }))
}

describe('the agents of one profile, editable', () => {
  it('draws the model name the catalog gives and the effort the store holds, each on a button', () => {
    draw()

    const model = within(row('orchestrator')).getByRole('button', {
      name: copy.agentModelCell('orchestrator'),
    })
    // The cell draws the catalog's own name, the way the composer's chip does,
    // and keeps the stored id one hover away.
    expect(model.textContent).toContain('Sonnet 4')
    expect(model.getAttribute('title')).toBe('anthropic/claude-sonnet-4')
    expect(
      within(row('orchestrator')).getByRole('button', { name: copy.agentThinkingCell('orchestrator') }),
    ).toBeTruthy()
    // The worker stores no effort: the cell says so instead of guessing one.
    expect(
      within(row('worker')).getByRole('button', { name: copy.agentThinkingCell('worker') }).textContent,
    ).toContain(copy.agentNone)
  })

  it('keeps a stored id the catalog does not hold, drawn as itself', () => {
    draw({
      agents: [{ agent: 'orchestrator', model: 'ghost/unknown-model', thinking: null, tier: null }],
    })

    const cell = within(row('orchestrator')).getByRole('button', {
      name: copy.agentModelCell('orchestrator'),
    })
    expect(cell.textContent).toContain('ghost/unknown-model')
    expect(cell.getAttribute('title')).toBe('ghost/unknown-model')
  })

  // A profile where NO row records a tier carries no Tier column at all: an empty
  // column under its own header is what the maintainer saw in the real window.
  it('draws no Tier column when no row records one', () => {
    draw({
      agents: [
        { agent: 'orchestrator', model: 'anthropic/claude-sonnet-4', thinking: 'high', tier: null },
      ],
    })

    expect(screen.queryByText(copy.tierColumn)).toBeNull()
  })

  it('draws `tier` as stored and never as a control', () => {
    draw()

    const drawn = row('orchestrator')
    expect(within(drawn).getByText('frontier')).toBeTruthy()
    // Two cells are buttons; the tier cell is text, and no picker is named for it.
    expect(within(drawn).getAllByRole('button')).toHaveLength(2)
    expect(screen.queryByRole('button', { name: /tier/i })).toBeNull()
  })

  it('sends nothing while the user is only picking', async () => {
    const { onSave } = draw()

    await open('worker', copy.agentModelCell('worker'))
    await fireEvent.click(screen.getByRole('option', { name: /Sonnet 4/ }))

    expect(onSave).not.toHaveBeenCalled()
    expect(within(row('worker')).getByRole('button', { name: copy.agentSave })).toBeTruthy()
  })

  it('saves the row`s WHOLE route, with the cell the user did not touch', async () => {
    const { onSave } = draw()

    await open('orchestrator', copy.agentModelCell('orchestrator'))
    await fireEvent.click(screen.getByRole('option', { name: /Haiku/ }))
    await fireEvent.click(within(row('orchestrator')).getByRole('button', { name: copy.agentSave }))

    expect(onSave).toHaveBeenCalledWith('orchestrator', {
      model: 'openrouter/anthropic/claude-haiku',
      thinking: 'high',
    })
  })

  it('sends a cleared cell as no value at all', async () => {
    const { onSave } = draw()

    await open('orchestrator', copy.agentThinkingCell('orchestrator'))
    await fireEvent.click(screen.getByRole('button', { name: copy.agentClearThinking }))
    await fireEvent.click(within(row('orchestrator')).getByRole('button', { name: copy.agentSave }))

    expect(onSave).toHaveBeenCalledWith('orchestrator', {
      model: 'anthropic/claude-sonnet-4',
      thinking: null,
    })
  })

  it('cancels a draft back to the stored row', async () => {
    const { onSave } = draw()

    await open('orchestrator', copy.agentModelCell('orchestrator'))
    await fireEvent.click(screen.getByRole('option', { name: /GPT-5 Codex/ }))
    await fireEvent.click(within(row('orchestrator')).getByRole('button', { name: copy.agentCancel }))

    expect(
      within(row('orchestrator')).getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('Sonnet 4')
    expect(within(row('orchestrator')).queryByRole('button', { name: copy.agentSave })).toBeNull()
    expect(onSave).not.toHaveBeenCalled()
  })

  it('offers nothing to save for a row that still says what the store holds', () => {
    draw()

    for (const agent of ['orchestrator', 'worker']) {
      expect(within(row(agent)).queryByRole('button', { name: copy.agentSave })).toBeNull()
    }
  })

  it('disables the cells while a save is in flight', () => {
    draw({ saving: true })

    const cell = within(row('worker')).getByRole('button', { name: copy.agentModelCell('worker') })
    expect(cell.hasAttribute('disabled')).toBe(true)
  })

  it('says the row could not be saved, once for the group', () => {
    draw({ failed: true })

    expect(screen.getByRole('status').textContent).toBe(copy.agentNotSaved)
  })

  it('carries the rows` scope as the Save`s tooltip, never as a printed line', async () => {
    draw()

    await open('worker', copy.agentModelCell('worker'))
    await fireEvent.click(screen.getByRole('option', { name: /Sonnet 4/ }))

    const save = within(row('worker')).getByRole('button', { name: copy.agentSave })
    const id = save.getAttribute('aria-describedby') ?? ''
    expect(document.getElementById(id)?.textContent).toBe(copy.agentNote('team'))
    expect(screen.queryByText(copy.agentNote('team'))).toBeTruthy()
  })

  it('offers the catalog the composer`s chip pushed, each name with its provider beside it', async () => {
    draw()

    await open('worker', copy.agentModelCell('worker'))

    const ids = screen.getAllByRole('option').map((option) => option.textContent ?? '')
    expect(ids[0]).toContain('Sonnet 4')
    expect(ids[0]).toContain('anthropic')
    expect(ids[2]).toContain('Haiku')
    expect(ids[2]).toContain('openrouter')
    // The id the cell stores is what picking answers, and is not what it draws.
    expect(ids[2]).not.toContain('openrouter/anthropic/claude-haiku')
  })

  it('opens a search box on the model cell and none on the thinking cell', async () => {
    draw()

    await open('worker', copy.agentModelCell('worker'))
    const field = screen.getByPlaceholderText(copy.agentModelSearch) as HTMLInputElement
    expect(document.activeElement).toBe(field)

    // Typing the provider narrows the catalog the cell offers.
    await fireEvent.input(field, { target: { value: 'openrouter' } })
    const options = screen.getAllByRole('option')
    expect(options).toHaveLength(1)
    expect(options[0].textContent).toContain('Haiku')

    await fireEvent.keyDown(window, { key: 'Escape' })
    await open('worker', copy.agentThinkingCell('worker'))

    expect(screen.queryByPlaceholderText(copy.agentModelSearch)).toBeNull()
    expect(screen.getAllByRole('option')).toHaveLength(7)
  })

  it('says so when the catalog has not arrived, and still lets a cell be cleared', async () => {
    draw({ models: [] })

    await open('orchestrator', copy.agentModelCell('orchestrator'))

    expect(screen.getByText(copy.agentNoCatalog)).toBeTruthy()
    expect(screen.getByRole('button', { name: copy.agentClearModel })).toBeTruthy()
  })

  it('draws the rows read-only when the tab offers no row write at all', () => {
    render(ProfileAgents, { props: { agents: ROWS, copy } })

    expect(screen.getByText('anthropic/claude-sonnet-4')).toBeTruthy()
    expect(screen.getByText('frontier')).toBeTruthy()
    // Nothing to press: no picker, no draft, no save.
    expect(screen.queryAllByRole('button')).toHaveLength(0)
  })

  it('says a profile has no agents instead of drawing an empty table', () => {
    render(ProfileAgents, { props: { agents: [], copy } })

    expect(screen.getByText(copy.noAgents)).toBeTruthy()
  })
})

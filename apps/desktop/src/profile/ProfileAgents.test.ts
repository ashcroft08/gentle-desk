// The Agent rows of one profile, editable (profiles-editor T4, artboard 06 state 3
// `data-go="edit"`; every profile the tab lists, profile-management L8): one row
// per agent, its model and its thinking level each a button that opens a picker -
// the app's own model catalog for the model, the seven efforts for the thinking.
// Without an edit handler the same table is drawn read-only.
//
// Since T6b (L20) a row SAVES NOTHING: it answers the CARD's draft, and the card's
// own foot is what writes, once, every row the card changed. What is pinned here is
// therefore the row's own job: the cells, the draft it answers, and the rules it
// never breaks. The save itself is pinned in `ProfilePanel.draft.test.ts`.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type { ModelChoiceView as Model } from '../contract/bindings'
import type { AgentDraft } from './agent-draft'
import ProfileAgents from './ProfileAgents.svelte'
import SOURCE from './ProfileAgents.svelte?raw'
import { profileCopy } from './copy'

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

/** The rows, drawn as one card's editor. */
function draw(over: Record<string, unknown> = {}) {
  const onEdit = vi.fn()
  render(ProfileAgents, { props: { agents: ROWS, copy, models: MODELS, onEdit, ...over } })
  return { onEdit }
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

  it('answers the card with the row`s WHOLE route, never a patch', async () => {
    const { onEdit } = draw()

    await open('orchestrator', copy.agentModelCell('orchestrator'))
    await fireEvent.click(screen.getByRole('option', { name: /Haiku/ }))

    // Both cells travel, the one the user did not touch included.
    expect(onEdit).toHaveBeenCalledWith('orchestrator', {
      model: 'openrouter/anthropic/claude-haiku',
      thinking: 'high',
    })
  })

  it('answers a cleared cell with no value at all, never an empty string twice', async () => {
    const { onEdit } = draw()

    await open('orchestrator', copy.agentThinkingCell('orchestrator'))
    await fireEvent.click(screen.getByRole('button', { name: copy.agentClearThinking }))

    expect(onEdit).toHaveBeenCalledWith('orchestrator', {
      model: 'anthropic/claude-sonnet-4',
      thinking: '',
    })
  })

  it('draws the draft the card holds, so Cancelar in the foot puts the row back', async () => {
    const { rerender } = render(ProfileAgents, {
      props: { agents: ROWS, copy, models: MODELS, onEdit: () => {} },
    })
    await open('worker', copy.agentModelCell('worker'))
    await fireEvent.click(screen.getByRole('option', { name: /Sonnet 4/ }))

    const draft: Record<string, AgentDraft> = {
      worker: { model: 'anthropic/claude-sonnet-4', thinking: '' },
    }
    await rerender({ agents: ROWS, copy, models: MODELS, rows: draft, onEdit: () => {} })
    expect(
      within(row('worker')).getByRole('button', { name: copy.agentModelCell('worker') }).textContent,
    ).toContain('Sonnet 4')

    // The card's Cancelar hands the table an empty draft: the stored row is back.
    await rerender({ agents: ROWS, copy, models: MODELS, rows: {}, onEdit: () => {} })
    expect(
      within(row('worker')).getByRole('button', { name: copy.agentModelCell('worker') }).textContent,
    ).toContain('GPT-5 Codex')
  })

  it('offers no row action of its own: the card`s foot carries them (T6b)', () => {
    draw()

    for (const agent of ['orchestrator', 'worker']) {
      expect(within(row(agent)).queryByRole('button', { name: /^(save|cancel)$/i })).toBeNull()
    }
  })

  it('disables the cells while a save is in flight', () => {
    draw({ saving: true })

    const cell = within(row('worker')).getByRole('button', { name: copy.agentModelCell('worker') })
    expect(cell.hasAttribute('disabled')).toBe(true)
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

// THE COLUMN THE TABLE GETS (the maintainer's horizontal scrollbar in Profile):
// the table is four columns of values that never wrap - an agent key, a model id
// up to ~35 characters, an effort - plus a 90 px effort column, and a table's
// min-content is a floor it cannot go under. With the status panel's 320 px column
// open the card is narrower than that floor, so the table ran past the card and
// the profile's own scroller drew a horizontal bar under everything.
//
// The stylesheet is read as TEXT out of the component's own `<style>` block, the
// way `ProfileTip.test.ts` reads its own: jsdom lays nothing out.
describe('the width the table asks for', () => {
  it('wraps its cells instead of holding the column open', () => {
    expect(rule('.agents th, .agents td')).toContain('overflow-wrap: anywhere')
  })

  it('stops asking for its min-content when the card is narrow', () => {
    // `table-layout: fixed` takes the columns from the card, never from the text:
    // a table that asks for its min-content cannot be narrower than it.
    const narrow = SHEET.slice(SHEET.indexOf('@container'))

    expect(SHEET).toContain('@container')
    expect(narrow).toContain('.agents')
    expect(narrow).toContain('table-layout: fixed')
  })

  it('measures itself against the box the card gives it, not the window', () => {
    // A container query answers for the CARD, which is what the panel's column
    // changes; the window says nothing about it.
    expect(rule('.agents-box')).toContain('container-type: inline-size')
  })

  it('draws the table inside that measured box', () => {
    draw()

    const box = document.querySelector('.agents-box')
    expect(box).not.toBeNull()
    expect(box?.querySelector('table.agents')).not.toBeNull()
  })

  // The maintainer's «en la parte de perfil un pequeño arreglo ... esa palabra
  // hay suficiente espacio a su izquierda»: the 90 px effort/tier column plus the
  // base `overflow-wrap: anywhere` broke "RAZONAMIENTO" as "RAZONAMIE / NTO". The
  // HEADING must stay whole while the body cells keep breaking long tokens.
  it('never breaks the effort and tier headings mid-word, and keeps body cells wrappable', () => {
    const head = rule('th.eff')

    expect(head).toContain('white-space: nowrap')
    expect(head).toContain('overflow-wrap: normal')
    // Long agent keys, model ids and effort values still break in the body.
    expect(rule('.agents th, .agents td')).toContain('overflow-wrap: anywhere')
    const body = rule('td.eff')
    expect(body).not.toBe('')
    expect(body).not.toContain('white-space: nowrap')
    expect(body).not.toContain('overflow-wrap: normal')
  })

  it('lets the heading column take the width its word asks for, not a hard 90 px', () => {
    const head = rule('th.eff')

    expect(head).not.toContain('width: 90px')
    expect(head).toContain('width: 1%')
  })

  // In the narrow card (status panel open) the fixed layout takes the column
  // widths from the card: the heading column gets a share that holds the word,
  // and past the last room it clips with an ellipsis instead of breaking
  // mid-word or growing the profile's horizontal scroller.
  it('keeps the heading whole inside a narrow card instead of scrolling sideways', () => {
    const narrow = SHEET.slice(SHEET.indexOf('@container'))
    const head = narrow.match(/th\.eff\s*\{([^}]*)\}/)?.[1] ?? ''

    expect(head).toContain('width: 30%')
    expect(head).toContain('overflow: hidden')
    expect(head).toContain('text-overflow: ellipsis')
    expect(head).not.toContain('white-space: normal')
  })
})

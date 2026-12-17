// The Profile tab as the resdesign orders it (profile-management T6a, L17, L19,
// L21, L25, L26, L27): the "Este chat" band, the profile cards in the artboard's
// order, the menu filtered by card kind, apply actions that name THAT card's
// profile, and every explanation as an accessible tooltip. One test per rule.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type {
  ChatProfileView_Serialize as ChatProfile,
  ModelChoiceView as Model,
} from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile, definition } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = profileCopy('en')

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openrouter', model_id: 'anthropic/claude-haiku', name: 'Haiku', reasoning: true },
  { provider: 'openai', model_id: 'gpt-5-codex', name: 'GPT-5 Codex', reasoning: true },
]

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(over: Partial<ChatProfile> = {}) {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view: chatProfile(over), models: MODELS, active: true },
  })
}

/** One card's head button, by the name it opens with. */
function head(name: RegExp): HTMLElement {
  return screen.getByRole('button', { name })
}

/** The body a card head controls. */
function body(name: RegExp): HTMLElement {
  const id = head(name).getAttribute('aria-controls') ?? ''
  const node = document.getElementById(id)
  if (node === null) throw new Error('the head controls no body')
  return node
}

/** The description a control points at with `aria-describedby`. */
function tipOf(control: HTMLElement): HTMLElement {
  const id = control.getAttribute('aria-describedby')
  if (id === null) throw new Error('the control carries no description')
  const node = document.getElementById(id)
  if (node === null) throw new Error('the described node is not drawn')
  return node
}

/** Every intent the page asked the shell for, in order. */
function intents(type: string): Record<string, unknown>[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === type)
    .map((intent) => intent.data as never)
}

/** Picks one model in the picker `label` opens, as a person would. */
async function pick(label: string, choice: string | RegExp): Promise<void> {
  const field = screen.getByRole('button', { name: label })
  await fireEvent.click(field)
  const list = screen.getByRole('listbox', { name: label })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

describe('the "Este chat" band', () => {
  it('names the profile this chat uses, with the default tag only when unbound', () => {
    draw()

    const band = screen.getByRole('region', { name: copy.kicker })
    expect(within(band).getByText(copy.kicker)).toBeTruthy()
    expect(within(band).getByRole('heading', { level: 2, name: /team/ })).toBeTruthy()
    expect(within(band).getByText(copy.tagDefault)).toBeTruthy()
    // No action lives in the band: the unbind left the tab (L21), and choosing a
    // profile happens on that profile's card.
    expect(within(band).queryAllByRole('button')).toHaveLength(0)
  })

  it('drops the tag for a chat that bound its own profile', () => {
    draw({ bound: 'fast', bound_from_session_file: true })

    const band = screen.getByRole('region', { name: copy.kicker })
    expect(within(band).getByRole('heading', { level: 2, name: /fast/ })).toBeTruthy()
    expect(within(band).queryByText(copy.tagDefault)).toBeNull()
    expect(within(band).queryByRole('button')).toBeNull()
  })

  it('carries the approximation as the name`s accessible description, on hover and on focus', async () => {
    draw()

    const heading = screen.getByRole('heading', { level: 2, name: /team/ })
    const control = heading.querySelector('[aria-describedby]') as HTMLElement
    expect(control).toBeTruthy()
    // Keyboard-reachable: the name is a tab stop of its own (L25).
    expect(control.getAttribute('tabindex')).toBe('0')
    const tip = tipOf(control)
    expect(tip.getAttribute('role')).toBe('tooltip')
    expect(tip.textContent).toBe(copy.approximation)

    await fireEvent.focus(control)
    expect(tip.classList.contains('on')).toBe(true)
    await fireEvent.blur(control)
    expect(tip.classList.contains('on')).toBe(false)
    await fireEvent.mouseEnter(control)
    expect(tip.classList.contains('on')).toBe(true)
  })
})

describe('the card of a profile', () => {
  it('opens with its head, then the option rows, before the pickers, Fallback and Subagents', () => {
    draw()

    const team = body(/^team/)
    // The summary says its agents and whether it names a fallback (L19).
    expect(within(head(/^team/)).getByText('3 agents \u00b7 with fallback')).toBeTruthy()
    expect(within(head(/^fast/)).getByText('1 agent \u00b7 no fallback')).toBeTruthy()

    const ordered = [
      within(team).getByRole('radiogroup', { name: copy.modeLabel }),
      within(team).getByRole('radiogroup', { name: copy.controlledLabel }),
      within(team).getByRole('region', { name: copy.orchestratorLabel }),
      within(team).getByRole('region', { name: copy.fallbackLabel }),
      within(team).getByRole('heading', { level: 4, name: copy.subagentsLabel }),
    ]
    for (let index = 1; index < ordered.length; index += 1) {
      expect(
        ordered[index - 1].compareDocumentPosition(ordered[index]) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy()
    }
    // The two option rows sit at the top, BEFORE the model/thinking pickers.
    expect(
      ordered[0].compareDocumentPosition(ordered[2]) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy()
    expect(
      ordered[1].compareDocumentPosition(ordered[2]) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy()
  })

  it('draws the orchestrator as the pair of pickers and keeps the orchestrator out of the table', () => {
    draw()

    const team = body(/^team/)
    expect(
      within(team).getByRole('button', { name: copy.agentModelCell('orchestrator') }),
    ).toBeTruthy()
    expect(
      within(team).getByRole('button', { name: copy.agentThinkingCell('orchestrator') }),
    ).toBeTruthy()
    // The subagents table holds the other rows and no orchestrator row.
    expect(within(team).getByRole('row', { name: /^explore/ })).toBeTruthy()
    expect(within(team).getByRole('row', { name: /^worker/ })).toBeTruthy()
    expect(within(team).queryByRole('row', { name: /^orchestrator/ })).toBeNull()
  })

  it('saves an orchestrator route under THAT profile`s name', async () => {
    draw()

    const team = body(/^team/)
    await pick(copy.agentModelCell('orchestrator'), /Haiku/)
    // One Save for the whole card since T6b (L20); this card is the one in use, so
    // its own profile is applied here right after the write.
    await fireEvent.click(within(team).getByRole('button', { name: copy.card.save }))

    expect(intents('SaveChatProfileAgent')).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'team',
        agent: 'orchestrator',
        model: 'openrouter/anthropic/claude-haiku',
        thinking: 'high',
      },
    ])
  })

  it('edits the chain it drew, under the key the file holds', async () => {
    draw()

    const team = body(/^team/)
    await pick(copy.fallbackModel(1), /Sonnet 4/)
    await fireEvent.click(within(team).getByRole('button', { name: copy.card.save }))

    expect(intents('SaveChatProfileChain')).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'team',
        agent: '*',
        steps: [
          { model: 'anthropic/claude-sonnet-4', thinking: 'low' },
          { model: 'openai/gpt-5-codex', thinking: 'medium' },
        ],
      },
    ])
  })

  it('gives a profile with no fallback its orchestrator chain, with no key picker', async () => {
    const bare = definition('bare', {
      agents: [{ agent: 'orchestrator', model: null, thinking: null, tier: null }],
      chains: [],
    })
    draw({ profiles: [bare], default_profile: 'bare' })

    const card = body(/^bare/)
    expect(within(card).getByText(copy.withoutFallback)).toBeTruthy()
    await fireEvent.click(within(card).getByRole('button', { name: copy.addFallback }))
    await pick(copy.fallbackModel(1), /Haiku/)
    await fireEvent.click(within(card).getByRole('button', { name: copy.card.save }))

    expect(intents('SaveChatProfileNewChain')).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'bare',
        key: 'orchestrator',
        steps: [{ model: 'openrouter/anthropic/claude-haiku', thinking: null }],
      },
    ])
  })

  it('saves the mode of the card it was switched in', async () => {
    draw()
    await fireEvent.click(head(/^fast/))

    const fast = body(/^fast/)
    await fireEvent.click(
      within(fast).getByRole('radio', { name: copy.modeFullDelegation }),
    )
    await fireEvent.click(within(fast).getByRole('button', { name: copy.card.save }))

    expect(intents('SaveChatProfileMode')).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'full-delegation' },
    ])
  })
})

describe('the card`s actions', () => {
  it('applies the profile of the card the action was clicked from', async () => {
    draw()
    await fireEvent.click(head(/^fast/))

    const fast = body(/^fast/)
    await fireEvent.click(within(fast).getByRole('button', { name: copy.card.use }))

    expect(intents('ApplyChatProfile')).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
    ])
  })

  it('offers no "use in this chat" on the card this chat already runs', () => {
    draw()

    const team = body(/^team/)
    expect(within(team).queryByRole('button', { name: copy.card.use })).toBeNull()
    // Its save is the action that also applies it here (L24).
    expect(within(team).getByText(copy.card.appliesOnSave)).toBeTruthy()
  })

  it('filters the default card`s menu down to the three plain actions', async () => {
    draw()

    // The default card that this chat also uses draws neither apply item (L27).
    await fireEvent.click(screen.getByRole('button', { name: copy.actionsFor('team') }))
    const menu = await screen.findByRole('menu', { name: copy.actionsFor('team') })
    expect(within(menu).getAllByRole('menuitem').map((item) => item.textContent?.trim())).toEqual([
      copy.rename,
      copy.duplicateAs('team-copy'),
      copy.delete,
    ])
  })

  it('offers the five actions on another profile, each with its own tooltip, and applies THAT one', async () => {
    draw()

    await fireEvent.click(screen.getByRole('button', { name: copy.actionsFor('fast') }))
    const menu = await screen.findByRole('menu', { name: copy.actionsFor('fast') })
    const items = within(menu).getAllByRole('menuitem')
    expect(items.map((item) => item.textContent?.trim())).toEqual([
      copy.apply.useInChat,
      copy.useAsDefault,
      copy.rename,
      copy.duplicateAs('fast-copy'),
      copy.delete,
    ])
    // Every item explains itself through its own description (L26).
    for (const item of items) {
      expect(tipOf(item).getAttribute('role')).toBe('tooltip')
      expect((tipOf(item).textContent ?? '').length).toBeGreaterThan(0)
    }

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.apply.useInChat }))
    expect(intents('ApplyChatProfile')).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
    ])
  })

  it('asks the owner`s confirmation for the full default apply of THAT profile', async () => {
    draw()

    await fireEvent.click(screen.getByRole('button', { name: copy.actionsFor('fast') }))
    const menu = await screen.findByRole('menu', { name: copy.actionsFor('fast') })
    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.useAsDefault }))

    expect(intents('ApplyChatProfile')).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'default', confirmation: null },
    ])
  })
})

describe('every explanation is a tooltip, and the removed blocks are gone', () => {
  it('keeps the scope notes as descriptions instead of printed lines', () => {
    draw()

    const team = body(/^team/)
    // The card's Save explains what it writes and what it applies (L24, L26).
    const save = within(team).getByRole('button', { name: copy.card.save })
    expect(tipOf(save).textContent).toBe(copy.card.tipSaveUsed)
    // The mode's explanation belongs to its title, not to a line under it.
    const modeGroup = within(team).getByRole('radiogroup', { name: copy.modeLabel })
    const modeTitle = within(modeGroup.parentElement as HTMLElement).getByRole('heading', {
      level: 4,
      name: copy.modeLabel,
    })
    expect(tipOf(modeTitle).textContent).toBe(copy.modeNote('team'))
  })

  it('no longer draws the terminal footer, the top routes block or any of the old actions', () => {
    draw()

    expect(screen.queryByText(copy.footer)).toBeNull()
    expect(screen.queryByRole('button', { name: copy.editInTerminal })).toBeNull()
    expect(screen.queryByText(copy.editNote)).toBeNull()
    // The read-only ORQUESTADOR/FALLBACK summary and its apply buttons are gone.
    expect(screen.queryByRole('region', { name: copy.routesLabel })).toBeNull()
    expect(screen.queryByRole('button', { name: copy.apply.makeDefault })).toBeNull()
    // The unbind and the key-picking new-chain action left the tab too.
    expect(screen.queryByRole('button', { name: /unbind|Quitar de este chat/i })).toBeNull()
    expect(screen.queryByRole('button', { name: copy.newChain.newChain })).toBeNull()
  })

  it('keeps the pin group last, after every profile card', () => {
    draw()

    const pin = head(/^Pin/)
    const lastCard = head(/^fast/)
    expect(lastCard.compareDocumentPosition(pin) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  it('speaks Spanish in the same tick, tooltips included', async () => {
    const spanish = profileCopy('es')
    draw()

    setLanguage('es')
    await tick()

    expect(screen.getByRole('region', { name: spanish.kicker })).toBeTruthy()
    expect(screen.getByRole('heading', { level: 4, name: spanish.subagentsLabel })).toBeTruthy()
    expect(within(body(/^team/)).getByText(spanish.tipFallback)).toBeTruthy()
    expect(screen.queryByText(copy.tipFallback)).toBeNull()
  })
})

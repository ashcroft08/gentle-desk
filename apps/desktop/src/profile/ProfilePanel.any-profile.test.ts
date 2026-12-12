// EVERY profile the tab lists is editable from the tab, not only the one this
// chat uses (profile-management L8, S1, S3, S4, S8): an agent row, an existing
// chain and a new chain of a profile this chat does NOT run are written under THAT
// profile's own name, because each write names its profile and only STORES the
// definition - it applies nothing to any chat. What stays the used profile's is
// its own: the mode switch, `Use in this chat` and `Make default`.
//
// One test per rule: the row, the chain, the new chain, the two apply outcomes
// staying the used profile's, and a failure that lands on the profile that failed.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type {
  ChatProfileView_Serialize as ChatProfile,
  ModelChoiceView as Model,
} from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The tab's own words in English, read through the dictionary (D4). */
const copy = profileCopy('en')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openai', model_id: 'gpt-5-codex', name: 'GPT-5 Codex', reasoning: true },
]

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(over: { view?: ChatProfile | null } = {}) {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view: chatProfile(), models: MODELS, active: true, ...over },
  })
}

/** The body of one group, by the id its head controls. */
function body(name: RegExp): HTMLElement {
  const control = screen.getByRole('button', { name })
  return document.getElementById(control.getAttribute('aria-controls') ?? '') as HTMLElement
}

/** Opens one profile's group and answers its body. */
async function open(name: RegExp): Promise<HTMLElement> {
  await fireEvent.click(screen.getByRole('button', { name }))
  return body(name)
}

/** Every agent-row save the page asked the shell for, in order. */
function agentSaves(): Record<string, unknown>[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === 'SaveChatProfileAgent')
    .map((intent) => intent.data as never)
}

/** Every chain save the page asked the shell for, in order. */
function chainSaves(): Record<string, unknown>[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === 'SaveChatProfileChain')
    .map((intent) => intent.data as never)
}

/** Every new chain the page asked the shell for, in order. */
function newChainSaves(): Record<string, unknown>[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === 'SaveChatProfileNewChain')
    .map((intent) => intent.data as never)
}

/** Every apply the page asked the shell for, in order. */
function applies(): Record<string, unknown>[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === 'ApplyChatProfile')
    .map((intent) => intent.data as never)
}

/** The Save of ONE agent row: the chain editor beside it has a Save of its own. */
function rowSave(scope: HTMLElement, agent: string): HTMLButtonElement {
  const row = within(scope).getByRole('row', { name: new RegExp(`^${agent}`) })
  return within(row).getByRole('button', { name: copy.agentSave }) as HTMLButtonElement
}

/** Picks one model in the picker `field` opens, as a person would. */
async function pick(field: HTMLElement, choice: string | RegExp): Promise<void> {
  await fireEvent.click(field)
  const list = screen.getByRole('listbox', { name: field.getAttribute('aria-label') ?? '' })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

describe('a profile this chat does not use, edited from the tab', () => {
  it('leaves the used profile`s own rows editable, saved under its own name', async () => {
    draw()
    const team = body(/^team/)

    await pick(
      within(team).getByRole('button', { name: copy.agentModelCell('orchestrator') }),
      /gpt-5-codex/,
    )
    await fireEvent.click(rowSave(team, 'orchestrator'))

    expect(agentSaves()).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'team',
        agent: 'orchestrator',
        model: 'openai/gpt-5-codex',
        thinking: 'high',
      },
    ])
  })

  it('edits one agent row and saves it under THAT profile`s name', async () => {
    draw()
    const fast = await open(/^fast/)

    // The row is a control, and the note names the profile being edited.
    await pick(within(fast).getByRole('button', { name: copy.agentModelCell('worker') }), /gpt-5-codex/)
    await fireEvent.click(rowSave(fast, 'worker'))

    expect(agentSaves()).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'fast',
        agent: 'worker',
        model: 'openai/gpt-5-codex',
        thinking: 'low',
      },
    ])
    expect(within(fast).getByText(copy.agentNote('fast'))).toBeTruthy()
  })

  it('edits an existing chain and saves it under THAT profile`s name', async () => {
    draw()
    const fast = await open(/^fast/)
    const editor = within(fast).getByRole('group', { name: 'worker' })

    await fireEvent.input(within(editor).getByRole('textbox', { name: copy.chainModel(1) }), {
      target: { value: 'openai/gpt-edited' },
    })
    await fireEvent.click(within(editor).getByRole('button', { name: copy.chainSave }))

    expect(chainSaves()).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'fast',
        agent: 'worker',
        steps: [{ model: 'openai/gpt-edited', thinking: 'low' }],
      },
    ])
    expect(within(fast).getByText(copy.chainNote('fast'))).toBeTruthy()
  })

  it('offers `Nueva cadena` there, and creates it under THAT profile`s name', async () => {
    draw()
    const fast = await open(/^fast/)

    await fireEvent.click(within(fast).getByRole('button', { name: copy.newChain.newChain }))
    const dialog = screen.getByRole('dialog', { name: copy.newChain.title })
    // The dialog says which profile it writes, and `*` is the one key fast has free.
    expect(within(dialog).getByText(copy.newChain.sub('fast'))).toBeTruthy()
    await fireEvent.click(within(dialog).getByRole('button', { name: /^\*/ }))
    await pick(
      within(dialog).getByRole('button', { name: copy.newChain.modelLabel }),
      /gpt-5-codex/,
    )
    await fireEvent.click(within(dialog).getByRole('button', { name: copy.newChain.save }))

    expect(newChainSaves()).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'fast',
        key: '*',
        steps: [{ model: 'openai/gpt-5-codex', thinking: null }],
      },
    ])
  })

  it('keeps the mode switch and the two apply outcomes on the used profile only', async () => {
    draw()
    const fast = await open(/^fast/)

    expect(within(fast).queryByRole('radiogroup')).toBeNull()
    expect(within(fast).queryByRole('button', { name: copy.apply.useInChat })).toBeNull()
    expect(within(fast).queryByRole('button', { name: copy.apply.makeDefault })).toBeNull()

    await fireEvent.click(screen.getByRole('button', { name: copy.apply.useInChat }))

    expect(applies()).toEqual([
      { chat_id: 'foreground_chat', profile: 'team', mode: 'session', confirmation: null },
    ])
  })

  it('draws a failed row save on the profile that failed, and on no other', async () => {
    const drawn = draw()
    const fast = await open(/^fast/)

    await pick(within(fast).getByRole('button', { name: copy.agentModelCell('worker') }), /gpt-5-codex/)
    await fireEvent.click(rowSave(fast, 'worker'))

    // The answer: nothing was written, and the re-read truth is the same store.
    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ agents_failed: true }),
      models: MODELS,
      active: true,
    })

    const lines = screen.getAllByText(copy.agentNotSaved)
    expect(lines).toHaveLength(1)
    expect(body(/^fast/).contains(lines[0])).toBe(true)
    expect(body(/^team/).contains(lines[0])).toBe(false)
  })

  it('never carries one chat`s failure into another chat`s group', async () => {
    const drawn = draw()
    const fast = await open(/^fast/)

    await pick(within(fast).getByRole('button', { name: copy.agentModelCell('worker') }), /gpt-5-codex/)
    await fireEvent.click(rowSave(fast, 'worker'))

    // Another chat's own view: its notice belongs to ITS used profile, never to
    // the profile the previous chat was editing.
    await drawn.rerender({
      chatId: 'other_chat',
      view: chatProfile({ chat_id: 'other_chat', agents_failed: true }),
      models: MODELS,
      active: true,
    })

    const lines = screen.getAllByText(copy.agentNotSaved)
    expect(lines).toHaveLength(1)
    expect(body(/^team/).contains(lines[0])).toBe(true)
    expect(body(/^fast/).contains(lines[0])).toBe(false)
  })

  it('draws a failed new chain on the profile that failed, and on no other', async () => {
    const drawn = draw()
    const fast = await open(/^fast/)

    await fireEvent.click(within(fast).getByRole('button', { name: copy.newChain.newChain }))
    const dialog = screen.getByRole('dialog', { name: copy.newChain.title })
    await fireEvent.click(within(dialog).getByRole('button', { name: /^\*/ }))
    await pick(
      within(dialog).getByRole('button', { name: copy.newChain.modelLabel }),
      /gpt-5-codex/,
    )
    await fireEvent.click(within(dialog).getByRole('button', { name: copy.newChain.save }))

    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ new_chain_failed: true }),
      models: MODELS,
      active: true,
    })

    const lines = screen.getAllByText(copy.newChain.notSaved)
    expect(lines).toHaveLength(1)
    expect(body(/^fast/).contains(lines[0])).toBe(true)
    expect(body(/^team/).contains(lines[0])).toBe(false)
  })
})

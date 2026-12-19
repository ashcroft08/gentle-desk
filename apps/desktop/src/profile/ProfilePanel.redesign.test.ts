// The Perfil modal's master-detail redesign (profile-master-detail, S1-S3):
// the left column lists the profiles with their tags and selection and opens the
// pin view; the right column edits the selected profile (header, switches,
// orchestrator, FALLBACK panel, SUBAGENTS panel, footer), owns one sparse draft
// per profile, saves the selected profile and applies it to this chat, and keeps
// the management menu with its dialogs. One test per rule, EN and ES.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type {
  ChatProfileView_Serialize as ChatProfile,
  ModelChoiceView as Model,
} from '../contract/bindings'
import { language, setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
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
function draw(over: Partial<ChatProfile> = {}, extra: Record<string, unknown> = {}) {
  return render(ProfilePanel, {
    props: {
      chatId: 'foreground_chat',
      view: chatProfile(over),
      models: MODELS,
      active: true,
      ...extra,
    },
  })
}

/** The left column: its own complementary landmark. */
function left(): HTMLElement {
  return screen.getByRole('complementary', { name: profileCopy(language.current).profilesLabel })
}

/** One profile's row in the left list, by its leading name. */
function row(name: string): HTMLElement {
  return within(left()).getByRole('button', { name: new RegExp(`^${name}(\\s|$)`) })
}

/** The row's secondary line. */
function sublineOf(name: string): string {
  return row(name).querySelector('.pvprosub')?.textContent?.trim() ?? ''
}

/** The right column editor of one profile. */
function editor(name = 'team'): HTMLElement {
  return screen.getByRole('region', { name })
}

/** Every intent the page asked the shell for, in order, the read and language aside. */
function sent(): { type: string; data: Record<string, unknown> }[] {
  const quiet = new Set(['RefreshChatProfile', 'SetLanguage'])
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => !quiet.has(intent.type))
    .map((intent) => ({ type: intent.type, data: (intent.data ?? {}) as Record<string, unknown> }))
}

/** Picks one value in the picker `label` opens, as a person would. */
async function pick(scope: HTMLElement, label: string, choice: string | RegExp): Promise<void> {
  await fireEvent.click(within(scope).getByRole('button', { name: label }))
  const list = screen.getByRole('listbox', { name: label })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

/** The menu of one profile, opened from its row kebab in the left list. */
async function menu(name = 'team'): Promise<HTMLElement> {
  await fireEvent.click(within(left()).getByRole('button', { name: copy.actionsFor(name) }))
  return await screen.findByRole('menu', { name: copy.actionsFor(name) })
}

describe('the left column: profiles, tags, selection and pin', () => {
  it('lists the profiles in store order with the header count, the New action and the used/default tags', () => {
    draw()

    expect(within(left()).getByText(copy.profilesLabel)).toBeTruthy()
    expect(within(left()).getByText('2')).toBeTruthy()
    expect(within(left()).getByRole('button', { name: copy.create.newProfile })).toBeTruthy()

    const rows = within(left())
      .getAllByRole('button')
      .filter((button) => button.classList.contains('pvpro'))
    expect(rows.map((button) => button.querySelector('.pvproname')?.textContent?.trim())).toEqual([
      'team',
      'fast',
    ])
  })

  it('draws its own kebab on every defined profile row and keeps the editor header free of one', () => {
    draw()

    const teamKebab = within(left()).getByRole('button', { name: copy.actionsFor('team') })
    const fastKebab = within(left()).getByRole('button', { name: copy.actionsFor('fast') })
    expect(teamKebab.closest('li')).toBe(row('team').closest('li'))
    expect(fastKebab.closest('li')).toBe(row('fast').closest('li'))
    expect(within(editor('team')).queryByRole('button', { name: copy.actionsFor('team') })).toBeNull()
    expect(within(editor('team')).queryByRole('button', { name: /Profile actions for/ })).toBeNull()
  })

  it('opens a non-selected row menu for that row profile without changing the selection', async () => {
    draw()

    const fastMenu = await menu('fast')
    expect(within(fastMenu).getAllByRole('menuitem').map((item) => item.textContent?.trim())).toEqual([
      copy.apply.useInChat,
      copy.useAsDefault,
      copy.rename,
      copy.duplicateAs('fast-copy'),
      copy.delete,
    ])
    await fireEvent.click(within(fastMenu).getByRole('menuitem', { name: copy.apply.useInChat }))

    expect(sent()).toEqual([
      {
        type: 'ApplyChatProfile',
        data: { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
      },
    ])
    expect(row('team').getAttribute('aria-pressed')).toBe('true')
    expect(row('fast').getAttribute('aria-pressed')).toBe('false')
    expect(editor('team')).toBeTruthy()
  })

  it('marks the selected used/default row with the accent tint, the dot and the secondary line', () => {
    draw()

    expect(row('team').getAttribute('aria-pressed')).toBe('true')
    expect(row('team').classList.contains('sel')).toBe(true)
    expect(row('team').querySelector('.pvdot')).not.toBeNull()
    expect(sublineOf('team')).toBe('In this chat \u00b7 Default \u00b7 3 agents')

    expect(row('fast').getAttribute('aria-pressed')).toBe('false')
    expect(row('fast').classList.contains('sel')).toBe(false)
    expect(row('fast').querySelector('.pvdot')).toBeNull()
    expect(sublineOf('fast')).toBe('1 agent \u00b7 no fallback')
  })

  it('keeps the neutral Default tag in the left list when another profile is selected', async () => {
    draw()

    await fireEvent.click(row('fast'))

    expect(row('fast').getAttribute('aria-pressed')).toBe('true')
    expect(sublineOf('team')).toContain(copy.tagDefault)
    expect(within(editor('fast')).queryByText(copy.tagDefault)).toBeNull()
    expect(within(editor('fast')).queryByText(copy.tagHere)).toBeNull()
  })

  it('toggles the pin editor with the Pin row and keeps no Back to profile control', async () => {
    draw()

    const pinButton = within(left()).getByRole('button', {
      name: new RegExp(`^${copy.pinTitle}`),
    })
    expect(pinButton.getAttribute('aria-pressed')).toBe('false')
    await fireEvent.click(pinButton)

    expect(pinButton.getAttribute('aria-pressed')).toBe('true')
    const pins = screen.getByRole('region', { name: copy.pinTitle })
    expect(
      (within(pins).getByRole('combobox', { name: copy.pinPick(copy.pinRepo) }) as HTMLSelectElement)
        .value,
    ).toBe('fast')
    expect(screen.queryByRole('region', { name: 'team' })).toBeNull()
    expect(screen.queryByRole('button', { name: /back to profile/i })).toBeNull()
    expect(screen.queryByText(/back to profile/i)).toBeNull()

    await fireEvent.click(pinButton)

    expect(pinButton.getAttribute('aria-pressed')).toBe('false')
    expect(editor('team')).toBeTruthy()
    expect(screen.queryByRole('region', { name: copy.pinTitle })).toBeNull()
  })
})

describe('the right column: the selected profile editor', () => {
  it('draws the selected profile header, sub-line and badges without a kebab', () => {
    draw()

    const team = editor('team')
    expect(within(team).getByRole('heading', { level: 2, name: 'team' })).toBeTruthy()
    expect(within(team).getByText(copy.tagHere)).toBeTruthy()
    expect(within(team).getByText(copy.tagDefault)).toBeTruthy()
    expect(within(team).getByText('3 agents \u00b7 2 fallbacks configured')).toBeTruthy()
    expect(within(team).queryByRole('button', { name: copy.actionsFor('team') })).toBeNull()
  })

  it('switches the right editor to the clicked profile, with its own counts and no used badge', async () => {
    draw()

    await fireEvent.click(row('fast'))

    const fast = editor('fast')
    expect(within(fast).getByRole('heading', { level: 2, name: 'fast' })).toBeTruthy()
    expect(within(fast).queryByText(copy.tagHere)).toBeNull()
    expect(within(fast).queryByText(copy.tagDefault)).toBeNull()
    expect(within(fast).getByText('1 agent \u00b7 no fallbacks')).toBeTruthy()
  })

  it('draws the switches on one row, then orchestrator, FALLBACK, SUBAGENTS and the footer in order', () => {
    draw()

    const team = editor('team')
    const mode = within(team).getByRole('radiogroup', { name: copy.modeLabel })
    const controlled = within(team).getByRole('radiogroup', { name: copy.controlledLabel })
    const orchestrator = within(team).getByRole('region', { name: copy.orchestratorLabel })
    const fallback = within(team).getByRole('region', { name: copy.fallbackLabel })
    const subagents = within(team).getByRole('heading', {
      level: 4,
      name: new RegExp(`^${copy.subagentsLabel} \\u00b7 2$`),
    })
    const save = within(team).getByRole('button', { name: copy.card.save })

    expect(mode.closest('.pvswitchrow')).toBe(controlled.closest('.pvswitchrow'))
    const ordered = [mode, controlled, orchestrator, fallback, subagents, save]
    for (let index = 1; index < ordered.length; index += 1) {
      expect(
        ordered[index - 1].compareDocumentPosition(ordered[index]) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy()
    }
  })

  it('draws the FALLBACK panel add action and the SUBAGENTS panel model & thinking notice', () => {
    draw()

    const team = editor('team')
    const fallback = within(team).getByRole('region', { name: copy.fallbackLabel })
    expect(within(fallback).getByRole('button', { name: copy.addFallback })).toBeTruthy()
    expect(within(fallback).getByRole('button', { name: copy.fallbackModel(1) })).toBeTruthy()
    expect(within(fallback).getByRole('button', { name: copy.fallbackThinking(1) })).toBeTruthy()
    expect(within(team).getByText(copy.modelThinkingLabel)).toBeTruthy()
    expect(within(team).getByRole('row', { name: /^worker/ })).toBeTruthy()
    expect(within(team).getByRole('row', { name: /^explore/ })).toBeTruthy()
    expect(within(team).queryByRole('row', { name: /^orchestrator/ })).toBeNull()
    expect(team.querySelector('.pvmodelpair .pvplab')).not.toBeNull()
    expect(team.querySelector('.pvthinkpair .pvplab')).not.toBeNull()
    expect(team.querySelector('.pvstep .pvmodel')).not.toBeNull()
    expect(team.querySelector('.pvstep .pvthink')).not.toBeNull()
  })

  it('draws the footer note, the apply actions, Cancel and the primary Save changes, disabled while clean', () => {
    draw()

    const team = editor('team')
    expect(within(team).getByText(copy.card.saveNote)).toBeTruthy()
    expect(
      (within(team).getByRole('button', { name: copy.card.use }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect(
      (within(team).getByRole('button', { name: copy.apply.makeDefault }) as HTMLButtonElement)
        .disabled,
    ).toBe(true)
    expect(within(team).getByRole('button', { name: copy.card.cancel })).toBeTruthy()
    const save = within(team).getByRole('button', { name: copy.card.save }) as HTMLButtonElement
    expect(save.disabled).toBe(true)
    expect(save.classList.contains('primary')).toBe(true)
  })

  it('draws the close control in the header when the modal owns one', async () => {
    const onClose = vi.fn()
    draw({}, { closeLabel: 'Close', onClose })

    const close = screen.getByRole('button', { name: 'Close' })
    await fireEvent.click(close)

    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('keeps the editor header and footer fixed outside the scrolling body', () => {
    draw()

    const team = editor('team')
    const fixed = team.querySelector('.pvefixed') as HTMLElement
    const scroll = team.querySelector('.pvescroll') as HTMLElement
    const foot = team.querySelector('.pvfoot') as HTMLElement
    const heading = within(team).getByRole('heading', { level: 2, name: 'team' })
    const kebab = within(left()).getByRole('button', { name: copy.actionsFor('team') })
    const subagents = within(team).getByRole('region', { name: copy.subagentsLabel })

    expect(fixed.contains(heading)).toBe(true)
    expect(fixed.contains(kebab)).toBe(false)
    expect(scroll.contains(kebab)).toBe(false)
    expect(left().contains(kebab)).toBe(true)
    expect(scroll.contains(heading)).toBe(false)
    expect(scroll.contains(subagents)).toBe(true)
    expect(scroll.contains(foot)).toBe(false)
    expect(team.lastElementChild).toBe(foot)
  })
})

describe('the selected profile draft and its Save changes sequence', () => {
  it('Save changes stores the selected profile and applies nothing, even when it is not the used one', async () => {
    draw()
    await fireEvent.click(row('fast'))
    const fast = editor('fast')

    await pick(fast, copy.agentModelCell('worker'), /Sonnet 4/)
    const save = within(fast).getByRole('button', { name: copy.card.save }) as HTMLButtonElement
    expect(save.disabled).toBe(false)
    await fireEvent.click(save)

    await waitFor(() => expect(sent()).toHaveLength(1))
    expect(sent().map((intent) => intent.type)).toEqual(['SaveChatProfileAgent'])
    expect(sent()[0].data).toMatchObject({
      profile: 'fast',
      agent: 'worker',
      model: 'anthropic/claude-sonnet-4',
    })
  })

  it('Use in this chat in the foot saves the draft and applies that profile to this chat', async () => {
    draw()
    await fireEvent.click(row('fast'))
    const fast = editor('fast')

    await pick(fast, copy.agentModelCell('worker'), /Sonnet 4/)
    await fireEvent.click(within(fast).getByRole('button', { name: copy.card.saveAndUse }))

    await waitFor(() => expect(sent()).toHaveLength(2))
    expect(sent().map((intent) => intent.type)).toEqual([
      'SaveChatProfileAgent',
      'ApplyChatProfile',
    ])
    expect(sent()[1].data).toEqual({
      chat_id: 'foreground_chat',
      profile: 'fast',
      mode: 'session',
      confirmation: null,
    })
  })

  it('writes the profiles document before the fallback chain', async () => {
    draw()
    const team = editor('team')

    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await pick(team, copy.fallbackModel(1), /Sonnet 4/)
    await fireEvent.click(within(team).getByRole('button', { name: copy.card.save }))

    await waitFor(() => expect(sent()).toHaveLength(2))
    expect(sent().map((intent) => intent.type)).toEqual([
      'SaveChatProfileAgent',
      'SaveChatProfileChain',
    ])
  })

  it('shows the apply-failure notice after a successful write and never doubles the generic notice', async () => {
    const drawn = draw()
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(within(team).getByRole('button', { name: copy.card.saveAndUse }))
    await waitFor(() => expect(sent().some((intent) => intent.type === 'ApplyChatProfile')).toBe(true))

    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ apply_notice: 'no_answer' }),
      models: MODELS,
      active: true,
    })

    expect(within(editor('team')).getByText(copy.card.savedNotApplied)).toBeTruthy()
    expect(screen.queryByText(copy.apply.notices.no_answer)).toBeNull()
  })

  it('discards the selected profile draft and its pending apply notice on Cancel', async () => {
    const drawn = draw()
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(within(team).getByRole('button', { name: copy.card.saveAndUse }))
    await waitFor(() => expect(sent().some((intent) => intent.type === 'ApplyChatProfile')).toBe(true))
    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ apply_notice: 'no_answer' }),
      models: MODELS,
      active: true,
    })
    expect(within(editor('team')).getByText(copy.card.savedNotApplied)).toBeTruthy()

    await fireEvent.click(within(editor('team')).getByRole('button', { name: copy.card.cancel }))

    expect(
      within(editor('team'))
        .getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('Sonnet 4')
    expect(within(editor('team')).queryByText(copy.card.savedNotApplied)).toBeNull()
  })

  it('keeps each profile`s unsaved draft while switching profiles', async () => {
    draw()

    await pick(editor('team'), copy.agentModelCell('orchestrator'), /Haiku/)
    expect(
      (within(editor('team')).getByRole('button', { name: copy.card.save }) as HTMLButtonElement)
        .disabled,
    ).toBe(false)

    await fireEvent.click(row('fast'))
    expect(
      (within(editor('fast')).getByRole('button', { name: copy.card.save }) as HTMLButtonElement)
        .disabled,
    ).toBe(true)

    await fireEvent.click(row('team'))
    expect(
      within(editor('team'))
        .getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('Haiku')
    expect(
      (within(editor('team')).getByRole('button', { name: copy.card.save }) as HTMLButtonElement)
        .disabled,
    ).toBe(false)
  })

  it('disables every control and both footer actions while a save slot is busy', () => {
    draw({ saving: true })
    const team = editor('team')

    expect(
      (within(team).getByRole('button', { name: copy.card.save }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect(
      (within(team).getByRole('button', { name: copy.card.cancel }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect(
      (
        within(team).getByRole('radio', {
          name: copy.modeFullDelegation,
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(true)
  })

  it('cancels the selected profile draft on Escape while focus is inside the editor', async () => {
    draw()
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    expect(
      (within(team).getByRole('button', { name: copy.card.save }) as HTMLButtonElement).disabled,
    ).toBe(false)

    within(team).getByRole('radio', { name: copy.modeOrganic }).focus()
    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(
      within(editor('team'))
        .getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('Sonnet 4')
    expect(sent()).toEqual([])
  })

  it('leaves a draft alone when Escape belongs to an open picker', async () => {
    draw()
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(
      within(editor('team')).getByRole('radio', { name: copy.modeFullDelegation }),
    )

    await fireEvent.click(
      within(editor('team')).getByRole('button', { name: copy.agentModelCell('orchestrator') }),
    )
    expect(screen.getByRole('listbox', { name: copy.agentModelCell('orchestrator') })).toBeTruthy()
    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(
      within(editor('team'))
        .getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('Haiku')
  })
})

describe('the row kebab and its management dialogs', () => {
  it('keeps each row menu actions and sends its rename, duplicate and delete for a non-selected profile', async () => {
    draw()

    let opened = await menu('fast')
    expect(within(opened).getAllByRole('menuitem').map((item) => item.textContent?.trim())).toEqual([
      copy.apply.useInChat,
      copy.useAsDefault,
      copy.rename,
      copy.duplicateAs('fast-copy'),
      copy.delete,
    ])

    await fireEvent.click(within(opened).getByRole('menuitem', { name: copy.rename }))
    const renameDialog = screen.getByRole('dialog')
    expect(within(renameDialog).getByText(copy.renameTitle('fast'))).toBeTruthy()
    await fireEvent.input(within(renameDialog).getByRole('textbox'), {
      target: { value: 'faster' },
    })
    await fireEvent.click(within(renameDialog).getByRole('button', { name: copy.renameSave }))
    expect(sent().filter((intent) => intent.type === 'RenameChatProfile')).toEqual([
      {
        type: 'RenameChatProfile',
        data: { chat_id: 'foreground_chat', profile: 'fast', name: 'faster' },
      },
    ])

    opened = await menu('fast')
    await fireEvent.click(within(opened).getByRole('menuitem', { name: copy.duplicateAs('fast-copy') }))
    const duplicateDialog = screen.getByRole('dialog')
    expect(within(duplicateDialog).getByText(copy.duplicateTitle('fast'))).toBeTruthy()
    await fireEvent.click(within(duplicateDialog).getByRole('button', { name: copy.duplicateSave }))
    expect(sent().filter((intent) => intent.type === 'DuplicateChatProfile')).toEqual([
      {
        type: 'DuplicateChatProfile',
        data: { chat_id: 'foreground_chat', profile: 'fast', name: 'fast-copy' },
      },
    ])

    opened = await menu('fast')
    await fireEvent.click(within(opened).getByRole('menuitem', { name: copy.delete }))
    const deleteDialog = screen.getByRole('dialog')
    expect(within(deleteDialog).getByText(copy.deleteTitle('fast'))).toBeTruthy()
    await fireEvent.click(within(deleteDialog).getByRole('button', { name: copy.deleteConfirm('fast') }))
    expect(sent().filter((intent) => intent.type === 'DeleteChatProfile')).toEqual([
      {
        type: 'DeleteChatProfile',
        data: { chat_id: 'foreground_chat', profile: 'fast', default: null },
      },
    ])
    expect(row('team').getAttribute('aria-pressed')).toBe('true')
    expect(editor('team')).toBeTruthy()
  })

  it('still creates a profile from the left header dialog', async () => {
    draw()

    await fireEvent.click(within(left()).getByRole('button', { name: copy.create.newProfile }))
    await fireEvent.input(screen.getByRole('textbox', { name: copy.create.nameLabel }), {
      target: { value: 'fresh' },
    })
    await fireEvent.click(screen.getByRole('button', { name: copy.create.save }))

    expect(sent().filter((intent) => intent.type === 'SaveChatProfileNew')).toEqual([
      {
        type: 'SaveChatProfileNew',
        data: { chat_id: 'foreground_chat', name: 'fresh', source: 'team' },
      },
    ])
  })
})

describe('the approximation notice and both languages', () => {
  it('keeps the approximation on the In this chat pill as an accessible tooltip', async () => {
    draw()

    const pill = within(editor('team')).getByText(copy.tagHere)
    const control = pill.closest('[aria-describedby]') as HTMLElement
    expect(control).toBeTruthy()
    const id = control.getAttribute('aria-describedby') ?? ''
    const tip = document.getElementById(id)
    expect(tip?.getAttribute('role')).toBe('tooltip')
    expect(tip?.textContent).toBe(copy.approximation)
    await fireEvent.focus(control)
    expect(tip?.classList.contains('on')).toBe(true)
    await fireEvent.blur(control)
    expect(tip?.classList.contains('on')).toBe(false)
  })

  it('keeps the approximation for a bound profile and its origin', () => {
    draw({ bound: 'fast', bound_from_session_file: true, bound_origin: 'user' })

    expect(within(editor('fast')).getByText(copy.tagHere)).toBeTruthy()
    expect(screen.getByText(copy.approximation)).toBeTruthy()
  })

  it('flips the whole modal to neutral Spanish in the same tick', async () => {
    const spanish = profileCopy('es')
    draw()

    setLanguage('es')
    await tick()

    expect(within(left()).getByText(spanish.profilesLabel)).toBeTruthy()
    expect(sublineOf('team')).toBe('En este chat \u00b7 Predeterminado \u00b7 3 agentes')
    const team = editor('team')
    expect(within(team).getByText('3 agentes \u00b7 2 fallbacks configurados')).toBeTruthy()
    expect(within(team).getByText(spanish.modelThinkingLabel)).toBeTruthy()
    expect(
      within(team).getByRole('heading', {
        level: 4,
        name: new RegExp(`^${spanish.subagentsLabel} \\u00b7 2$`),
      }),
    ).toBeTruthy()
    expect(within(team).getByText(spanish.card.saveNote)).toBeTruthy()
    expect(within(team).getByRole('button', { name: spanish.card.cancel })).toBeTruthy()
    expect(within(team).getByRole('button', { name: spanish.card.save })).toBeTruthy()
    expect(within(team).getByRole('button', { name: spanish.apply.makeDefault })).toBeTruthy()
    expect(
      within(team).getByRole('button', { name: spanish.addFallback }),
    ).toBeTruthy()
    expect(
      within(left()).getByRole('button', { name: new RegExp(`^${spanish.pinTitle}`) }),
    ).toBeTruthy()
    expect(screen.queryByText(copy.card.saveNote)).toBeNull()
  })
})

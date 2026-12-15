// Creating a profile from the Profile tab (profile-management T1, S1, S4, S9):
// the quiet action sits beside the profile's name, it opens the dialog, the dialog
// asks the shell for THAT chat and the typed name, and the tab draws the store's
// truth - the re-read ledger - while a create that did not happen leaves one short
// line in the app's own words.
//
// Two house rules are pinned here rather than in the runtime: a pushed view is not
// a reason to write or to read again (L18), and creating STORES the definition
// without applying anything (S1, S8).
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import HEADER_SOURCE from './ProfilesHeader.svelte?raw'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = profileCopy('en')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** The tab as the shell draws it: the open tab of one chat. */
function draw(over: Partial<ChatProfile> = {}, chatId = 'foreground_chat') {
  return render(ProfilePanel, {
    props: { chatId, view: chatProfile(over), active: true },
  })
}

/** The quiet action the tab draws beside the profile's name. */
function action(): HTMLButtonElement {
  return screen.getByRole('button', { name: copy.create.newProfile }) as HTMLButtonElement
}

/** Every intent the page asked the shell for, in order. */
function intents(): unknown[] {
  return handlerArgs('dispatch_intent').map((args) => args.intent)
}

/** Every profile CREATE the page asked the shell for. */
function creates(): unknown[] {
  return intents().filter((intent) => (intent as { type: string }).type === 'SaveChatProfileNew')
}

/** The dialog the action opened, which the page draws over the tab. */
function dialog(): HTMLElement {
  return screen.getByRole('dialog', { name: copy.create.title })
}

/** Opens the dialog and types `name` into its one field. */
async function type(name: string): Promise<void> {
  await fireEvent.click(action())
  await fireEvent.input(within(dialog()).getByRole('textbox', { name: copy.create.nameLabel }), {
    target: { value: name },
  })
}

/** The dialog's own primary button: the tab's other Save buttons are not this. */
function save(): HTMLButtonElement {
  return within(dialog()).getByRole('button', { name: copy.create.save }) as HTMLButtonElement
}

describe('the create action beside the profile name', () => {
  it('draws it quiet, in the Profiles section beside the count, not in the chat`s band', () => {
    draw()

    // The name is the band`s heading; the create action lives with the list it
    // creates in (the redesign moved it there).
    const heading = screen.getByRole('heading', { level: 2, name: /team/ })
    expect(heading).toBeTruthy()
    expect(screen.getByText(copy.profilesLabel)).toBeTruthy()
    expect(action().disabled).toBe(false)
  })

  // The maintainer's «esto de nuevo perfil no se ve como boton parece mas texto»:
  // the action reuses the house secondary `.btn` (border, surface fill, focus
  // ring) and carries the app's plus icon instead of drawing as muted text.
  it('wears the house secondary button class and the plus icon, and is still a button', () => {
    draw()

    const button = action()
    expect(button.tagName).toBe('BUTTON')
    expect(button.classList.contains('btn')).toBe(true)
    const icon = button.querySelector('svg')
    expect(icon).not.toBeNull()
    expect(icon?.getAttribute('aria-hidden')).toBe('true')
    expect(button.textContent).toContain(copy.create.newProfile)

    // Its own rule positions the control and must not cancel `.btn`'s border,
    // fill and text colour with a transparent, muted text look.
    const sheet = HEADER_SOURCE.slice(
      HEADER_SOURCE.indexOf('<style>'),
      HEADER_SOURCE.indexOf('</style>'),
    ).replace(/\/\*[\s\S]*?\*\//g, '')
    const local = sheet.match(/\.pvnew\s*\{([^}]*)\}/)?.[1] ?? ''
    expect(local).toContain('margin-left: auto')
    expect(local).not.toContain('transparent')
    expect(local).not.toContain('color: var(--muted)')
  })

  it('is drawn disabled while a write is in flight, and writes nothing', async () => {
    draw({ saving: true })

    expect(action().disabled).toBe(true)
    await fireEvent.click(action())
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(creates()).toEqual([])
  })

  it('opens the dialog, which asks for the typed name and this chat alone', async () => {
    draw()

    await type('fresh')
    await fireEvent.click(save())

    expect(creates()).toEqual([
      {
        type: 'SaveChatProfileNew',
        data: { chat_id: 'foreground_chat', name: 'fresh', source: 'team' },
      },
    ])
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('asks for no name the store would refuse, and never applies anything', async () => {
    draw()

    await type('team two')

    expect(save().disabled).toBe(true)
    await fireEvent.click(save())
    expect(creates()).toEqual([])
    expect(
      intents().filter((intent) => (intent as { type: string }).type === 'ApplyChatProfile'),
    ).toEqual([])
  })

  it('says the store refused, in one line, and keeps drawing the re-read truth', () => {
    draw({ new_profile_failed: true })

    expect(screen.getByText(copy.create.notSaved)).toBeTruthy()
    // The ledger is the store's own truth, re-read after the attempt: the profiles
    // it holds are still drawn exactly as they came back.
    expect(screen.getByRole('button', { name: /^team/ })).toBeTruthy()
    expect(screen.getByRole('button', { name: /^fast/ })).toBeTruthy()
  })

  it('speaks Spanish in the same tick the language changes (S9)', async () => {
    const spanish = profileCopy('es')
    draw()

    setLanguage('es')
    await tick()

    // The action beside the name, and the dialog it opens, in the same words.
    expect(screen.getByRole('button', { name: spanish.create.newProfile })).toBeTruthy()
    await fireEvent.click(
      screen.getByRole('button', { name: spanish.create.newProfile }),
    )
    expect(screen.getByRole('dialog', { name: spanish.create.title })).toBeTruthy()
    expect(screen.getByText(spanish.create.rule)).toBeTruthy()
    expect(screen.getByText(spanish.create.sub('team'))).toBeTruthy()
    expect(screen.queryByText(copy.create.rule)).toBeNull()
    setLanguage('en')
  })

  it('leaves no line when the create worked', () => {
    draw()

    expect(screen.queryByText(copy.create.notSaved)).toBeNull()
  })

  it('writes once for one click, and no push makes it write again', async () => {
    const { rerender } = draw()

    await type('fresh')
    await fireEvent.click(save())
    expect(creates()).toHaveLength(1)

    // The pushes that answer the write are new views of the same chat: a save in
    // flight, a refusal, and the re-read that clears it. None of them is a reason
    // to write again (L18; the reads themselves are pinned in
    // `ProfilePanel.push.test.ts`, where the panel is mounted as the app mounts it).
    await rerender({ chatId: 'foreground_chat', view: chatProfile({ saving: true }), active: true })
    await rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ new_profile_failed: true }),
      active: true,
    })
    await rerender({ chatId: 'foreground_chat', view: chatProfile(), active: true })

    expect(creates()).toHaveLength(1)
  })
})

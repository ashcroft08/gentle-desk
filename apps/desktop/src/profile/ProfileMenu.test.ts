// One profile's quiet actions menu (profile-management T3, S5): the `...` beside
// its name, the three actions it offers, and the dialog each one opens - for THAT
// profile and no other. One test per rule, through the public menu.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { chatProfile, definition } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { profileCopy } from './copy'
import ProfileMenu from './ProfileMenu.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = profileCopy('en')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
})

/** The menu as one group draws it, for one profile of the fixture. */
function draw(over: { profile?: string; saving?: boolean } = {}) {
  const view = chatProfile()
  const profile = view.profiles.find((each) => each.name === (over.profile ?? 'team')) ?? definition('team')
  return render(ProfileMenu, {
    props: { chatId: 'foreground_chat', profile, view, copy, saving: over.saving ?? false },
  })
}

/** The trigger, by its own accessible name. */
function trigger(name = 'team'): HTMLElement {
  return screen.getByRole('button', { name: copy.actionsFor(name) })
}

/** Opens the menu the way the user opens it, and answers the card. */
async function open(name = 'team'): Promise<HTMLElement> {
  await fireEvent.click(trigger(name))
  return await screen.findByRole('menu', { name: copy.actionsFor(name) })
}

describe('the per-profile actions menu', () => {
  it('is one quiet button that names the profile it acts on', () => {
    draw()

    expect(trigger().getAttribute('aria-haspopup')).toBe('menu')
    expect(trigger().getAttribute('aria-expanded')).toBe('false')
  })

  it('offers its actions, with the suggested copy named in the item', async () => {
    // `fast` is not the default in the fixture, so its menu carries the choice too;
    // the three actions keep the order they always had.
    draw({ profile: 'fast' })
    const menu = await open('fast')

    const items = within(menu).getAllByRole('menuitem')
    expect(items.map((item) => item.textContent?.trim())).toEqual([
      copy.markDefault,
      copy.rename,
      copy.duplicateAs('fast-copy'),
      copy.delete,
    ])
  })

  it('does not offer to mark the profile that already IS the default', async () => {
    // The fixture's `active` is `team`, so that group's menu has nothing to choose.
    draw({ profile: 'team' })
    const menu = await open('team')

    const items = within(menu).getAllByRole('menuitem')
    expect(items.map((item) => item.textContent?.trim())).not.toContain(copy.markDefault)
  })

  it('offers to mark another profile as the default', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    expect(
      within(menu).getByRole('menuitem', { name: copy.markDefault }),
    ).toBeTruthy()
  })

  it('says what marking the default changes before it is chosen', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    expect(within(menu).getByText(copy.markDefaultNote)).toBeTruthy()
  })

  it('asks the shell to mark that profile, for that chat, in one write', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.markDefault }))

    expect(handlerArgs('dispatch_intent')[0].intent).toEqual({
      type: 'DefaultChatProfile',
      data: { chat_id: 'foreground_chat', profile: 'fast' },
    })
  })

  it('opens no dialog for the default: it is one write with nothing to confirm', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.markDefault }))

    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('opens the rename dialog for the profile it belongs to', async () => {
    draw()
    const menu = await open()

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.rename }))

    expect(await screen.findByRole('dialog')).toBeTruthy()
    expect(screen.getByText(copy.renameTitle('team'))).toBeTruthy()
  })

  it('opens the duplicate dialog on the name it suggested', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.duplicateAs('fast-copy') }))

    const field = (await screen.findByRole('textbox')) as HTMLInputElement
    expect(field.value).toBe('fast-copy')
  })

  it('opens the delete dialog with the neighbours of the profile it belongs to', async () => {
    // `fast` is the pinned one in the fixture and `team` is the default, so the
    // dialog of each says something different - which is the whole point of
    // reading them from the stores instead of guessing.
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.delete }))

    expect(screen.getByText(copy.deleteTitle('fast'))).toBeTruthy()
    expect(screen.getByText(copy.deletePin('repo'))).toBeTruthy()
    expect(screen.queryByText(copy.deleteDefault)).toBeNull()
  })

  it('draws every action disabled while a write is in flight, and opens nothing', async () => {
    draw({ saving: true })

    expect((trigger() as HTMLButtonElement).disabled).toBe(true)
    expect(screen.queryByRole('menu')).toBeNull()
  })
})

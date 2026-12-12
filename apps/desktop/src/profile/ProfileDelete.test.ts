// The delete-a-profile dialog (profile-management T3, S5, S9, L11 b): what goes,
// the default it requires before it confirms, and the red button that names the
// profile. One test per rule the task names, through the public dialog.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import type { Follows } from './manage'
import { manageCopy } from './manage-copy'
import ProfileDelete from './ProfileDelete.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const manage = manageCopy('en')

/** A profile that is not the default and that one pin layer names. */
const PLAIN: Follows = { agents: 3, chains: true, pins: ['repo'], isDefault: false }

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
})

/** The dialog as one group's menu opens it. */
function draw(
  over: { follows?: Follows; choices?: string[]; saving?: boolean; profile?: string } = {},
) {
  const onClose = vi.fn()
  const drawn = render(ProfileDelete, {
    props: {
      chatId: 'foreground_chat',
      profile: 'team',
      manage,
      follows: PLAIN,
      choices: ['fast'],
      onClose,
      ...over,
    },
  })
  return { ...drawn, onClose }
}

/** The red button, by the word it carries. */
function red(name = manage.deleteConfirm('team')): HTMLButtonElement {
  return screen.getByRole('button', { name }) as HTMLButtonElement
}

/** Every delete the page asked the shell for, in order. */
function deletes(): { chat_id: string; profile: string; default: string | null }[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data: never })
    .filter((intent) => intent.type === 'DeleteChatProfile')
    .map((intent) => intent.data)
}

describe('the delete dialog', () => {
  it('names what goes, from the stores it was handed', () => {
    draw()

    expect(screen.getByText(manage.deleteTitle('team'))).toBeTruthy()
    expect(screen.getByText(manage.deleteWhat(3))).toBeTruthy()
    expect(screen.getByText(manage.deleteChains)).toBeTruthy()
    expect(screen.getByText(manage.deletePin('repo'))).toBeTruthy()
    expect(screen.queryByText(manage.deleteDefault)).toBeNull()
  })

  it('says when the profile has no chains and no pin', () => {
    draw({ follows: { ...PLAIN, chains: false, pins: [] } })

    expect(screen.getByText(manage.deleteNoChains)).toBeTruthy()
    expect(screen.getByText(manage.deleteNoPin)).toBeTruthy()
  })

  it('names EVERY pin layer that names it, not only the winning one', () => {
    draw({ follows: { ...PLAIN, pins: ['local', 'repo'] } })

    expect(screen.getByText(manage.deletePin('local'))).toBeTruthy()
    expect(screen.getByText(manage.deletePin('repo'))).toBeTruthy()
    expect(screen.queryByText(manage.deleteNoPin)).toBeNull()
  })

  it('names the default when the profile going IS the default', () => {
    draw({ follows: { ...PLAIN, isDefault: true } })

    expect(screen.getByText(manage.deleteDefault)).toBeTruthy()
  })

  it('names the profile in its red button', () => {
    draw()

    expect(red().textContent).toBe('Delete team')
  })

  it('deletes a profile that is not the default with no default named', async () => {
    draw()

    await fireEvent.click(red())

    expect(deletes()).toEqual([
      { chat_id: 'foreground_chat', profile: 'team', default: null },
    ])
  })

  it('asks which profile becomes the default, and confirms only once one is chosen', async () => {
    draw({ follows: { ...PLAIN, isDefault: true } })

    expect(screen.getByLabelText(manage.deleteDefaultPick)).toBeTruthy()
    expect(red().disabled, 'the default is required before it confirms (L11 b)').toBe(true)
    expect(screen.getByText(manage.deleteNeedsDefault)).toBeTruthy()
    expect(deletes()).toEqual([])

    await fireEvent.change(screen.getByLabelText(manage.deleteDefaultPick), {
      target: { value: 'fast' },
    })

    expect(red().disabled).toBe(false)
    await fireEvent.click(red())
    expect(deletes()).toEqual([
      { chat_id: 'foreground_chat', profile: 'team', default: 'fast' },
    ])
  })

  it('offers the other profiles and never the one going', () => {
    draw({ follows: { ...PLAIN, isDefault: true }, choices: ['fast', 'other'] })

    const picker = screen.getByLabelText(manage.deleteDefaultPick) as HTMLSelectElement
    const options = Array.from(picker.options).map((option) => option.value)

    expect(options).toContain('fast')
    expect(options).toContain('other')
    expect(options).not.toContain('team')
  })

  it('refuses the only profile, and writes nothing', async () => {
    draw({ choices: [] })

    expect(screen.getByRole('alert').textContent).toBe(manage.deleteOnly('team'))
    expect(red().disabled).toBe(true)
    await fireEvent.click(red())
    expect(deletes()).toEqual([])
  })

  it('says the chat keeps its routing until a profile is applied again', () => {
    draw()

    expect(screen.getByText(manage.deleteKeepsChat)).toBeTruthy()
  })

  it('closes on Escape and on Cancel without writing', async () => {
    const { onClose } = draw()

    await fireEvent.keyDown(window, { key: 'Escape' })
    await fireEvent.click(screen.getByRole('button', { name: manage.cancel }))

    expect(onClose).toHaveBeenCalledTimes(2)
    expect(deletes()).toEqual([])
  })

  it('disables both buttons while the write is in flight', () => {
    draw({ saving: true })

    expect(
      (screen.getByRole('button', { name: manage.saving }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect(
      (screen.getByRole('button', { name: manage.cancel }) as HTMLButtonElement).disabled,
    ).toBe(true)
  })
})

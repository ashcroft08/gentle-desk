// The duplicate-a-profile dialog (profile-management T3, S5, S9): the name the
// copy is stored under, what it copies and what it does not. One test per rule
// the task names, through the public dialog.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { createCopy } from './create-copy'
import { manageCopy } from './manage-copy'
import ProfileDuplicate from './ProfileDuplicate.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const manage = manageCopy('en')
const copy = createCopy('en')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
})

/** The dialog as one group's menu opens it. */
function draw(over: { existing?: string[]; saving?: boolean; profile?: string } = {}) {
  const onClose = vi.fn()
  const drawn = render(ProfileDuplicate, {
    props: {
      chatId: 'foreground_chat',
      profile: 'team',
      copy,
      manage,
      existing: ['team', 'fast'],
      onClose,
      ...over,
    },
  })
  return { ...drawn, onClose }
}

/** The one field the dialog draws. */
function field(): HTMLInputElement {
  return screen.getByRole('textbox', { name: copy.nameLabel }) as HTMLInputElement
}

/** The dialog's confirming button. */
function save(): HTMLButtonElement {
  return screen.getByRole('button', { name: manage.duplicateSave }) as HTMLButtonElement
}

/** Every duplicate the page asked the shell for, in order. */
function duplicates(): { chat_id: string; profile: string; name: string }[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data: never })
    .filter((intent) => intent.type === 'DuplicateChatProfile')
    .map((intent) => intent.data)
}

describe('the duplicate dialog', () => {
  it('offers a name the store would keep, so the copy can be one click', () => {
    draw()

    expect(field().value).toBe('team-copy')
    expect(save().disabled).toBe(false)
  })

  it('moves the suggestion on when that name is taken too', () => {
    draw({ existing: ['team', 'fast', 'team-copy'] })

    expect(field().value).toBe('team-copy-2')
  })

  it('says what the copy carries and what it does not', () => {
    draw()

    expect(screen.getByText(manage.duplicateCopies)).toBeTruthy()
    expect(screen.getByText(manage.duplicateSkips)).toBeTruthy()
  })

  it('asks the shell for the duplicate of the profile into the typed name', async () => {
    const { onClose } = draw()

    await fireEvent.input(field(), { target: { value: 'copy-2' } })
    await fireEvent.click(save())

    expect(duplicates()).toEqual([
      { chat_id: 'foreground_chat', profile: 'team', name: 'copy-2' },
    ])
    expect(onClose).toHaveBeenCalledOnce()
  })

  it('refuses a name the store records, and sends nothing', async () => {
    draw()

    await fireEvent.input(field(), { target: { value: 'fast' } })

    expect(screen.getByRole('alert').textContent).toBe(copy.error({ kind: 'taken', name: 'fast' }))
    expect(save().disabled).toBe(true)
    expect(duplicates()).toEqual([])
  })

  it('closes on Escape and on Cancel without writing', async () => {
    const { onClose } = draw()

    await fireEvent.keyDown(window, { key: 'Escape' })
    await fireEvent.click(screen.getByRole('button', { name: manage.cancel }))

    expect(onClose).toHaveBeenCalledTimes(2)
    expect(duplicates()).toEqual([])
  })

  it('disables both buttons while the write is in flight', () => {
    draw({ saving: true })

    expect(
      (screen.getByRole('button', { name: manage.saving }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect(field().readOnly).toBe(true)
  })
})

// The rename-a-profile dialog (profile-management T3, S5, S9): the new name, the
// store's rule, and - before it confirms - which of the three neighbours follow.
// One test per rule the task names, through the public dialog and nothing internal.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import type { Follows } from './manage'
import { manageCopy } from './manage-copy'
import ProfileRename from './ProfileRename.svelte'
import { createCopy } from './create-copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const manage = manageCopy('en')
const copy = createCopy('en')

/** What nothing else names: the rename is one write. */
const ALONE: Follows = { agents: 2, chains: false, pins: [], isDefault: false }

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
})

/** The dialog as one group's menu opens it. */
function draw(over: { follows?: Follows; saving?: boolean; profile?: string } = {}) {
  const onClose = vi.fn()
  const drawn = render(ProfileRename, {
    props: {
      chatId: 'foreground_chat',
      profile: 'team',
      copy,
      manage,
      follows: ALONE,
      existing: ['fast'],
      onClose,
      ...over,
    },
  })
  return { ...drawn, onClose }
}

/** The one field the dialog draws. */
function field(): HTMLInputElement {
  return screen.getByRole('textbox', { name: manage.newName }) as HTMLInputElement
}

/** The dialog's confirming button. */
function save(): HTMLButtonElement {
  return screen.getByRole('button', { name: manage.renameSave }) as HTMLButtonElement
}

/** Every rename the page asked the shell for, in order. */
function renames(): { chat_id: string; profile: string; name: string }[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data: never })
    .filter((intent) => intent.type === 'RenameChatProfile')
    .map((intent) => intent.data)
}

describe('the rename dialog', () => {
  it('starts on the name the store holds and writes nothing until it changes', () => {
    draw()

    expect(field().value).toBe('team')
    expect(save().disabled).toBe(true)
  })

  it('asks the shell for the rename the user typed', async () => {
    const { onClose } = draw()

    await fireEvent.input(field(), { target: { value: 'team.v2' } })
    await fireEvent.click(save())

    expect(renames()).toEqual([
      { chat_id: 'foreground_chat', profile: 'team', name: 'team.v2' },
    ])
    expect(onClose).toHaveBeenCalledOnce()
  })

  it('refuses a name the store would not keep, and sends nothing', async () => {
    draw()

    await fireEvent.input(field(), { target: { value: 'team two' } })

    expect(screen.getByRole('alert').textContent).toBe(copy.error({ kind: 'unsafe-char', character: ' ' }))
    expect(save().disabled).toBe(true)
    expect(renames()).toEqual([])
  })

  it('refuses a name another profile already records', async () => {
    draw()

    await fireEvent.input(field(), { target: { value: 'fast' } })

    expect(screen.getByRole('alert').textContent).toBe(copy.error({ kind: 'taken', name: 'fast' }))
    expect(save().disabled).toBe(true)
  })

  it('says which neighbours follow, before it confirms', () => {
    draw({ follows: { agents: 2, chains: true, pins: ['repo'], isDefault: true } })

    expect(screen.getByText(manage.followIntro)).toBeTruthy()
    expect(screen.getByText(manage.followChains)).toBeTruthy()
    expect(screen.getByText(manage.followPin('repo'))).toBeTruthy()
    expect(screen.getByText(manage.followDefault)).toBeTruthy()
  })

  it('names EVERY pin layer that follows, not only the first', () => {
    draw({ follows: { agents: 2, chains: false, pins: ['local', 'repo'], isDefault: false } })

    expect(screen.getByText(manage.followPin('local'))).toBeTruthy()
    expect(screen.getByText(manage.followPin('repo'))).toBeTruthy()
  })

  it('says so when nothing else names the profile', () => {
    draw()

    expect(screen.getByText(manage.followNone)).toBeTruthy()
  })

  it('never claims a chain or a pin the stores did not report', () => {
    draw({ follows: { agents: 2, chains: false, pins: [], isDefault: true } })

    expect(screen.queryByText(manage.followChains)).toBeNull()
    expect(screen.queryByText(manage.followPin('repo'))).toBeNull()
    expect(screen.getByText(manage.followDefault)).toBeTruthy()
  })

  it('says the definition is stored and not applied', () => {
    draw()

    expect(screen.getByText(manage.renameSub)).toBeTruthy()
  })

  it('closes on Escape and on Cancel without writing', async () => {
    const { onClose } = draw()

    await fireEvent.input(field(), { target: { value: 'team.v2' } })
    await fireEvent.keyDown(window, { key: 'Escape' })
    await fireEvent.click(screen.getByRole('button', { name: manage.cancel }))

    expect(onClose).toHaveBeenCalledTimes(2)
    expect(renames()).toEqual([])
  })

  it('disables both buttons while the write is in flight', async () => {
    draw({ saving: true })

    await fireEvent.input(field(), { target: { value: 'team.v2' } })

    expect(
      (screen.getByRole('button', { name: manage.saving }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect(field().readOnly).toBe(true)
  })
})

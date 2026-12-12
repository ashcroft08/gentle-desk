// The head's unbind action (profile-management T5, S7): clearing THIS chat's
// session binding, drawn beside the line that says which profile the chat uses -
// and drawn only when the chat IS bound, because a chat that binds nothing has
// nothing to clear.
//
// One line says what happens before the click: the launches from now on go back to
// the profile this chat started with, the profile and the other chats are
// unchanged, and the orchestrator already running keeps its routing. A clear that
// did not happen says so in ONE line of its own, and nothing else on the head
// changes.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { tick } from 'svelte'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { profileCopy } from './copy'
import ProfileHead from './ProfileHead.svelte'
import { unbindCopy } from './unbind-copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = profileCopy('en')
/** The action's own words, which it rebuilds from the language it holds (D4). */
const words = unbindCopy('en')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** The head of a chat that bound `fast` to itself. */
function draw(
  over: {
    bound?: string | null
    applying?: boolean
    bindingFailed?: boolean
  } = {},
) {
  const bound = over.bound === undefined ? 'fast' : over.bound
  const view = chatProfile({
    bound,
    bound_from_session_file: bound !== null,
    bound_origin: bound === null ? null : 'user',
    applying: over.applying ?? false,
    binding_failed: over.bindingFailed ?? false,
  })
  return render(ProfileHead, { props: { view, copy } })
}

/** The unbind action, by the head's own words for it. */
function action(): HTMLElement | null {
  return screen.queryByRole('button', { name: words.unbind })
}

describe('the head unbinds a chat that IS bound', () => {
  it('draws the action beside the line that says which profile the chat uses', () => {
    draw()

    expect(action()).toBeTruthy()
    expect(screen.getByText(copy.lineSession('fast'))).toBeTruthy()
  })

  it('says what the clear does before it is clicked', () => {
    draw()

    expect(screen.getByText(words.unbindNote('fast'))).toBeTruthy()
  })

  it('asks the shell to clear THIS chat and no other', async () => {
    draw()

    await fireEvent.click(action() as HTMLElement)

    const intents = handlerArgs('dispatch_intent').map((args) => args.intent as { type: string })
    expect(intents.filter((intent) => intent.type === 'UnbindChatProfile')).toEqual([
      { type: 'UnbindChatProfile', data: { chat_id: 'foreground_chat' } },
    ])
  })

  it('is disabled while the chat is applying or clearing', () => {
    draw({ applying: true })

    expect((action() as HTMLButtonElement).disabled).toBe(true)
  })

  it('says in one line that the binding was not cleared', () => {
    draw({ bindingFailed: true })

    expect(screen.getByRole('status').textContent).toBe(words.unbindFailed)
  })

  it('says nothing at all when it worked', () => {
    draw()

    expect(screen.queryByText(words.unbindFailed)).toBeNull()
  })
})

describe('a chat that binds no profile', () => {
  it('draws no unbind action, because there is nothing to clear', () => {
    draw({ bound: null })

    expect(action()).toBeNull()
    expect(screen.queryByText(words.unbindNote('team'))).toBeNull()
  })

  it('keeps the line that says it follows the default', () => {
    draw({ bound: null })

    expect(screen.getByText(copy.lineDefault('team'))).toBeTruthy()
  })
})

describe('the words flip with the language', () => {
  it('draws the Spanish action and note in the same tick', async () => {
    draw()

    setLanguage('es')
    await tick()

    const spanish = unbindCopy('es')
    expect(screen.getByRole('button', { name: spanish.unbind })).toBeTruthy()
    expect(screen.getByText(spanish.unbindNote('fast'))).toBeTruthy()
  })
})

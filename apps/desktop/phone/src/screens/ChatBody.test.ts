// The conversation body while the chat's first snapshot has not arrived
// (phone-chat-states T3/S6, artboard chat_cargando.html): the body is busy, a
// quiet status row says the conversation is loading, a pulsing skeleton holds
// the space, and the composer stays drawn but disabled. A loaded chat with no
// rows keeps its honest empty message.

import '../../../src/test-support/dom-env'
import { cleanup, render, screen } from '@testing-library/svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { adoptLanguage } from '../../../src/i18n/language.svelte'
import { attachmentCopy } from '../attachments/copy'
import { composerCopy } from '../composer/copy'
import { phoneCopy } from '../copy'
import { filesCopy } from '../files/copy'
import { chat, detail, message } from '../../../src/test-support/phone'
import { phoneProfile } from '../test-support/profile'
import ChatBody from './ChatBody.svelte'

const ES = phoneCopy('es')
const EN = phoneCopy('en')
const ROW = chat('chat-one', { title: 'Seguimos con gentle-desk' })

beforeEach(() => adoptLanguage('es'))

afterEach(cleanup)

function body(view: 'chat' | 'tasks' | 'agents' | 'panel' | 'files' | 'profile', chatValue = null as ReturnType<typeof detail> | null, copy = ES, language: 'es' | 'en' = 'es') {
  return render(ChatBody, {
    view,
    chat: chatValue,
    now: 0,
    language,
    copy,
    onReload: () => {},
    onOpenAgent: vi.fn(),
  })
}

describe('a chat that is still opening (S6)', () => {
  it('replaces the empty thread with the busy loading body and skeleton', () => {
    const view = body('chat')

    expect(screen.queryByText(ES.emptyThread)).toBeNull()
    expect(view.container.querySelector('[aria-busy="true"]')).toBeTruthy()
    expect(screen.getByRole('status').textContent?.trim()).toBe('Cargando conversación...')
    expect(view.container.querySelector('.pwa-spin')).toBeTruthy()

    const skeleton = view.container.querySelector('.pwa-load-sk')
    expect(skeleton?.getAttribute('aria-hidden')).toBe('true')
    // Two user bubbles on the right and two assistant blocks of three lines.
    expect(skeleton?.querySelectorAll('.pwa-sk-u')).toHaveLength(2)
    const blocks = skeleton?.querySelectorAll('.pwa-sk-a') ?? []
    expect(blocks).toHaveLength(2)
    for (const block of blocks) {
      expect(block.querySelectorAll('.pwa-skl')).toHaveLength(3)
    }
    expect(skeleton?.querySelectorAll('.pwa-skl')).toHaveLength(6)
  })

  it('draws the composer disabled with the loading placeholder', () => {
    body('chat')

    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    expect(box.tagName).toBe('TEXTAREA')
    expect(box.disabled).toBe(true)
    expect(box.getAttribute('placeholder')).toBe('Escribe un mensaje...')
    expect(
      (screen.getByRole('button', { name: attachmentCopy('es').clip }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect(
      (screen.getByRole('button', { name: composerCopy('es').send }) as HTMLButtonElement).disabled,
    ).toBe(true)
  })

  it('mirrors the loading words in English', () => {
    body('chat', null, EN, 'en')

    expect(screen.getByRole('status').textContent?.trim()).toBe('Loading conversation...')
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    expect(box.disabled).toBe(true)
    expect(box.getAttribute('placeholder')).toBe('Write a message...')
  })

  it('shows the loading state on Tareas, Agentes, Panel, Archivos and Perfil too, never their stale empty text', () => {
    for (const viewName of ['tasks', 'agents', 'panel', 'files', 'profile'] as const) {
      body(viewName)
      expect(screen.queryByText(ES.emptyTasks)).toBeNull()
      expect(screen.queryByText(ES.emptyAgents)).toBeNull()
      expect(screen.getByText('Cargando conversación...')).toBeTruthy()
      cleanup()
    }
  })
})

describe('a chat snapshot whose rows are still pending (S1, S6)', () => {
  it('shows the loading screen when the snapshot says the rows are not loaded yet, even without the Opening mark', () => {
    const view = body(
      'chat',
      detail(ROW, {
        chat: chat('chat-one', { mark: 'Idle' }),
        items: [],
        rows_loaded: false,
      }),
    )

    expect(screen.queryByText(ES.emptyThread)).toBeNull()
    expect(view.container.querySelector('[aria-busy="true"]')).toBeTruthy()
    expect(screen.getByRole('status').textContent?.trim()).toBe('Cargando conversación...')
    expect(view.container.querySelector('.pwa-spin')).toBeTruthy()
    expect(view.container.querySelector('.pwa-load-sk')).toBeTruthy()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    expect(box.disabled).toBe(true)
    expect(
      (screen.getByRole('button', { name: composerCopy('es').send }) as HTMLButtonElement).disabled,
    ).toBe(true)
  })

  it('draws the rows as soon as they land, whatever rows_loaded says', () => {
    const view = body(
      'chat',
      detail(ROW, {
        chat: chat('chat-one', { mark: 'Idle' }),
        items: [message('msg-1', 'User', 'Hola')],
        rows_loaded: false,
      }),
    )

    expect(screen.getByText('Hola')).toBeTruthy()
    expect(screen.queryByText(ES.emptyThread)).toBeNull()
    expect(view.container.querySelector('[aria-busy="true"]')).toBeNull()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    expect(box.disabled).toBe(false)
  })

  it('keeps the pending snapshot on tasks, agents, panel, files and profile too', () => {
    for (const viewName of ['tasks', 'agents', 'panel', 'files', 'profile'] as const) {
      body(viewName, detail(ROW, { chat: chat('chat-one', { mark: 'Idle' }), items: [], rows_loaded: false }))
      expect(screen.queryByText(ES.emptyTasks)).toBeNull()
      expect(screen.queryByText(ES.emptyAgents)).toBeNull()
      expect(screen.getByText('Cargando conversación...')).toBeTruthy()
      cleanup()
    }
  })

  it('shows the honest empty message once the rows are loaded with zero rows', () => {
    const view = body(
      'chat',
      detail(ROW, { chat: chat('chat-one', { mark: 'Idle' }), items: [], rows_loaded: true }),
    )

    expect(screen.getByText(ES.emptyThread)).toBeTruthy()
    expect(view.container.querySelector('[aria-busy="true"]')).toBeNull()
  })
})

describe('a chat that is loaded', () => {
  it('keeps the honest empty message when the snapshot has zero rows', () => {
    const view = body('chat', detail(ROW, { items: [], rows_loaded: true }))

    expect(screen.getByText(ES.emptyThread)).toBeTruthy()
    expect(view.container.querySelector('[aria-busy="true"]')).toBeNull()
    expect(view.container.querySelector('.pwa-load-sk')).toBeNull()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    expect(box.disabled).toBe(false)
  })

  it('draws the Files view in the keep-alive host, with the chat\'s own copy', () => {
    const row = chat('chat-one', { workspace_id: null })
    const view = body('files', detail(row, { items: [], rows_loaded: true }))

    expect(view.container.querySelector('.pwa-files')).toBeTruthy()
    expect(screen.getByText(filesCopy('es').noWorkspace)).toBeTruthy()
  })

  it('draws the Profile view in the keep-alive host, with the chat\'s own profile', () => {
    const row = chat('chat-one')
    const view = body('profile', detail(row, { items: [], rows_loaded: true, profile: phoneProfile() }))

    expect(view.container.querySelector('.pwa-profile')?.textContent).toContain('fast')
  })
})

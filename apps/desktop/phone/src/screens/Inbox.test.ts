// The inbox screen (phone-access S5, artboard screen A): four cards in the
// artboard's order, one row per chat with the desktop's own mark, the preview line
// and the age - and nothing that could change anything (phase 1 is watch only).

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { chat } from '../../../src/test-support/phone'
import { phoneCopy } from '../copy'
import Inbox from './Inbox.svelte'

const ES = phoneCopy('es')
const MINUTE = 60 * 1000

/** The artboard's own four states, in the app's id order (the quiet one first). */
const CHATS = [
  chat('quiet', { title: 'Ayudame con el cv', mark: 'Idle', age_ms: 9 * 24 * 60 * MINUTE }),
  chat('answered', {
    title: 'Como hago para imprimir',
    mark: 'NewReply',
    preview: 'Primera captura (la mejor)',
    age_ms: 12 * MINUTE,
  }),
  chat('working', {
    title: 'Seguimos con gentle-desk',
    mark: 'Working',
    preview: 'bash \u00b7 cargo test -p gentle-core',
    age_ms: 0,
  }),
  chat('needs', {
    title: 'Revisa la migracion del perfil',
    mark: 'NeedsAttention',
    preview: 'Pregunta: marco Si o No en QA?',
    age_ms: 2 * MINUTE,
  }),
]

afterEach(cleanup)

describe('the inbox', () => {
  it("draws the artboard's four cards in its order, each with its count", () => {
    render(Inbox, { chats: CHATS, total: CHATS.length, language: 'es', copy: ES, onOpen: () => {} })

    const sections = screen.getAllByRole('region')
    expect(sections.map((section) => section.getAttribute('aria-label'))).toEqual([
      'Te necesitan',
      'Trabajando',
      'Respuesta nueva',
      'Abiertos',
    ])
    // The chat that needs the user is FIRST, whatever order the app sent.
    expect(sections[0].textContent).toContain('1')
    expect(sections[0].textContent).toContain('Revisa la migracion del perfil')
  })

  // The card is a column (artboard A): the group header on a line of its own,
  // ABOVE the chat rows, never beside the first one - the maintainer's phone
  // showed "ABIERTOS 1" bottom-left with the row pushed into the right half.
  it('puts the header on its own line, above every row of the card', () => {
    render(Inbox, { chats: CHATS, total: CHATS.length, language: 'es', copy: ES, onOpen: () => {} })

    const card = screen.getAllByRole('region')[0]
    const children = Array.from(card.children)

    expect(children[0].className).toBe('pwa-bh')
    expect(children.slice(1).map((child) => child.className)).toEqual(['pwa-chat'])
    // The header is the card's, not the row's: a row never wraps it.
    expect(children[0].querySelector('.pwa-chat')).toBeNull()
  })

  it('draws one row per chat: its title, its line and how long ago it moved', () => {
    render(Inbox, { chats: CHATS, total: CHATS.length, language: 'es', copy: ES, onOpen: () => {} })

    expect(screen.getByText('Como hago para imprimir')).toBeTruthy()
    expect(screen.getByText('Primera captura (la mejor)')).toBeTruthy()
    expect(screen.getByText('12 min')).toBeTruthy()
    expect(screen.getByText('9 d')).toBeTruthy()
    expect(screen.getByText('En vivo')).toBeTruthy()
  })

  it("wears the desktop's own mark, and names it, for every state", () => {
    render(Inbox, { chats: CHATS, total: CHATS.length, language: 'es', copy: ES, onOpen: () => {} })

    // The five marks the window draws keep the window's names (0.2.0, S3/D4); the
    // quiet state, which the window never draws, has the phone's own.
    expect(screen.getByRole('img', { name: 'Necesita atención' })).toBeTruthy()
    expect(screen.getByRole('img', { name: 'Trabajando' })).toBeTruthy()
    expect(screen.getByRole('img', { name: 'Respuesta nueva' })).toBeTruthy()
    expect(screen.getByRole('img', { name: 'Sin actividad' })).toBeTruthy()
  })

  it('says how many agents are going when the chat has no line to show', () => {
    const busy = chat('busy', { mark: 'Working', preview: null, agents: 2, agents_running: 2 })
    render(Inbox, { chats: [busy], total: 1, language: 'es', copy: ES, onOpen: () => {} })

    expect(screen.getByText('2 agentes \u00b7 2 en marcha')).toBeTruthy()
  })

  it('opens the chat that was tapped, and nothing else', async () => {
    const onOpen = vi.fn()
    render(Inbox, { chats: CHATS, total: CHATS.length, language: 'es', copy: ES, onOpen })

    await fireEvent.click(screen.getByText('Como hago para imprimir'))

    expect(onOpen).toHaveBeenCalledTimes(1)
    expect(onOpen.mock.calls[0][0]).toMatchObject({ id: 'answered' })
  })

  it('says so when the computer has no chat open at all', () => {
    render(Inbox, { chats: [], total: 0, language: 'es', copy: ES, onOpen: () => {} })

    expect(screen.getByText('No hay ningún chat abierto en la computadora')).toBeTruthy()
    expect(screen.queryAllByRole('region')).toEqual([])
  })

  it('says how many chats a bounded snapshot left out', () => {
    render(Inbox, { chats: CHATS, total: 70, language: 'es', copy: ES, onOpen: () => {} })

    expect(screen.getByText('66 chats más no se muestran')).toBeTruthy()
  })

  it('keeps the row DOM of every chat a new snapshot did not change', async () => {
    const view = render(Inbox, {
      chats: CHATS,
      total: CHATS.length,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })
    const quiet = screen.getByText('Ayudame con el cv').closest('.pwa-chat')
    const answered = screen.getByText('Como hago para imprimir').closest('.pwa-chat')

    await view.rerender({
      chats: CHATS.map((row) =>
        row.id === 'working' ? { ...row, preview: 'bash · otro comando' } : { ...row },
      ),
      total: CHATS.length,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByText('bash · otro comando')).toBeTruthy()
    expect(screen.getByText('Ayudame con el cv').closest('.pwa-chat')).toBe(quiet)
    expect(screen.getByText('Como hago para imprimir').closest('.pwa-chat')).toBe(answered)
  })

  it('draws the workspace of every card as its own folder line', () => {
    render(Inbox, { chats: CHATS, total: CHATS.length, language: 'es', copy: ES, onOpen: () => {} })

    const row = screen.getByText('Revisa la migracion del perfil').closest('.pwa-chat') as HTMLElement
    expect(row.textContent).toContain('gentle-desk')
    expect(row.querySelector('.pwa-folder')).toBeTruthy()
  })

  it('keeps the history entry and the bounded foot unchanged by the card redesign', () => {
    render(Inbox, {
      chats: CHATS,
      total: 70,
      savedTotal: 12,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByText('66 chats más no se muestran')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Abrir el historial, 12 conversaciones' })).toBeTruthy()
  })
})

// The one row that ends the inbox (phone-sessions S1, L7): the history is a screen
// of its own, and this is the only thing of it the inbox draws - with the real
// total of the filter that is on (S8).
describe('the row that opens the history', () => {
  it('says the section and its real total, and opens it', async () => {
    const onHistory = vi.fn()
    render(Inbox, {
      chats: CHATS,
      total: CHATS.length,
      language: 'es',
      copy: ES,
      savedTotal: 187,
      onOpen: () => {},
      onHistory,
    })

    const row = screen.getByRole('button', { name: 'Abrir el historial, 187 conversaciones' })
    expect(row.textContent).toContain('Historial')
    expect(row.textContent).toContain('187')
    // The history's own glyph, never a chat's state mark.
    expect(row.querySelector('.pwa-hist')).toBeTruthy()

    await fireEvent.click(row)
    expect(onHistory).toHaveBeenCalledTimes(1)
  })

  it('is drawn even when the computer has no chat open, so the history stays reachable', () => {
    render(Inbox, {
      chats: [],
      total: 0,
      savedTotal: 12,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByRole('button', { name: 'Abrir el historial, 12 conversaciones' })).toBeTruthy()
  })

  it('carries the filtered total, never the global one', () => {
    render(Inbox, {
      chats: CHATS,
      total: CHATS.length,
      filter: 'id-a',
      savedTotal: 64,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByRole('button', { name: 'Abrir el historial, 64 conversaciones' })).toBeTruthy()
  })

  it('offers the settings row under the history row (T13b)', async () => {
    const onSettings = vi.fn()
    render(Inbox, {
      chats: [],
      total: 0,
      language: 'es',
      copy: ES,
      onOpen: () => {},
      onSettings,
    })

    const row = screen.getByRole('button', { name: 'Abrir los ajustes' })
    expect(row.textContent).toContain('Ajustes')
    expect(row.classList.contains('pwa-settings-row')).toBe(true)
    await fireEvent.click(row)
    expect(onSettings).toHaveBeenCalledTimes(1)
  })
})

// S8: one chip narrows the cards, and the ONE thing it never hides is the chat that
// needs the reader - which then says where it is from on its own second line.
describe('the cards under a workspace filter', () => {
  const MINE = chat('mine', { title: 'Fix the sidebar mark', workspace_id: 'id-a', mark: 'Idle' })
  const OTHER = chat('other', {
    title: 'Diagnose stremio',
    workspace: 'Curriculum',
    workspace_id: 'id-b',
    mark: 'Working',
  })
  const WAITING = chat('waiting', {
    title: 'Revisa la migracion',
    workspace: 'Curriculum',
    workspace_id: 'id-b',
    mark: 'NeedsAttention',
    preview: 'Pregunta: marco Si o No?',
  })

  it('draws only the selected workspace and the chat that needs the reader', () => {
    render(Inbox, {
      chats: [MINE, OTHER, WAITING],
      total: 3,
      filter: 'id-a',
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByText('Fix the sidebar mark')).toBeTruthy()
    expect(screen.getByText('Revisa la migracion')).toBeTruthy()
    expect(screen.queryByText('Diagnose stremio')).toBeNull()
  })

  it('says on the foreign row where it is from, and never on a row of the filter', () => {
    render(Inbox, {
      chats: [MINE, OTHER, WAITING],
      total: 3,
      filter: 'id-a',
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    // The row that survived the filter carries its own workspace label.
    const waiting = screen.getByText('Revisa la migracion').closest('button') as HTMLElement
    expect(waiting.textContent).toContain('Curriculum')
    expect(waiting.textContent).toContain('Pregunta: marco Si o No?')

    // A row of the workspace that is on needs no label: it is where the reader is.
    const mine = screen.getByText('Fix the sidebar mark').closest('button') as HTMLElement
    expect(mine.textContent).not.toContain('Curriculum')
  })
})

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
    expect(screen.getByText('ahora')).toBeTruthy()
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
})

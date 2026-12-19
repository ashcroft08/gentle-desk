// The Engram viewer redraws its words in the same tick the language changes.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import EngramView from './EngramView.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

beforeEach(() => {
  setLanguage('en')
  resetTauriMock()
  setHandler('engram_projects', () => [
    { name: 'shop', observations: 3, sessions: 1, prompts: 2 },
  ])
  setHandler('engram_current_project', () => 'shop')
  setHandler('engram_observations', () => ({
    items: [
      {
        id: 1,
        kind: 'decision',
        title: 'Keep the view',
        content: '**What**: one',
        project: 'shop',
        scope: 'project',
        topic_key: null,
        revision_count: 1,
        created_at: '2026-01-01',
        updated_at: '2026-01-02',
        sections: [{ kind: 'what', body: 'one' }],
      },
    ],
    more: false,
  }))
  setHandler('engram_sessions', () => [
    {
      id: 's1',
      project: 'shop',
      started_at: '2026-01-01',
      ended_at: null,
      summary: null,
      observation_count: 1,
    },
  ])
})

afterEach(cleanup)

describe('the Engram viewer language flip', () => {
  it('flips the project bar, list and detail in the same tick', async () => {
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\shop' } })

    expect(await screen.findByRole('button', { name: 'Delete project' })).toBeTruthy()
    expect(screen.getByPlaceholderText('Search memories...')).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Sessions' })).toBeTruthy()
    expect(await screen.findByText('What')).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(screen.getByRole('button', { name: 'Eliminar proyecto' })).toBeTruthy()
    expect(screen.getByPlaceholderText('Buscar memorias...')).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Sesiones' })).toBeTruthy()
    expect(screen.getByText('Qué')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Actualizar' })).toBeTruthy()

    setLanguage('en')
  })
})

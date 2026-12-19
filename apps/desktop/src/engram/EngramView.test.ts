// The Engram viewer flow: project resolution, observations, search, pagination,
// and the destructive confirmations that must send `confirmed: true` only from
// the dialog's destructive button.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import EngramView from './EngramView.svelte'
import { engramCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

type Query = {
  project: string | null
  all_projects: boolean
  query: string | null
  limit: number
}

const PROJECTS = [
  { name: 'gentle-desk', observations: 101, sessions: 774, prompts: 954 },
  { name: 'shop', observations: 3, sessions: 1, prompts: 2 },
]

function observation(id: number, over: Record<string, unknown> = {}) {
  return {
    id,
    kind: 'decision',
    title: `Memory ${id}`,
    content: `**What**: body ${id}`,
    project: 'gentle-desk',
    scope: 'project',
    topic_key: null,
    revision_count: 1,
    created_at: '2026-01-01',
    updated_at: '2026-01-02',
    sections: [{ kind: 'what', body: `body ${id}` }],
    ...over,
  }
}

function serveView(options: {
  projects?: unknown[]
  current?: string | null
  observations?: (query: Query) => { items: unknown[]; more: boolean }
} = {}) {
  setHandler('engram_projects', () => options.projects ?? PROJECTS)
  setHandler('engram_current_project', () => options.current ?? null)
  setHandler('engram_observations', (args) => {
    const query = args.query as Query
    return options.observations ? options.observations(query) : { items: [observation(1)], more: false }
  })
}

beforeEach(() => {
  resetTauriMock()
})

afterEach(cleanup)

describe('the Engram viewer', () => {
  it('resolves the folder project and draws its memories and detail', async () => {
    serveView({ current: 'gentle-desk' })
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\gentle-desk' } })

    const select = (await screen.findByRole('combobox', { name: 'Projects' })) as HTMLSelectElement
    await waitFor(() => expect(select.value).toBe('gentle-desk'))
    expect(screen.getByRole('option', { name: 'gentle-desk (101 obs, 774 sessions)' })).toBeTruthy()
    expect(handlerArgs('engram_current_project')[0]).toEqual({ cwd: 'C:\\dev\\gentle-desk' })
    expect(handlerArgs('engram_observations')[0].query).toMatchObject({
      project: 'gentle-desk',
      all_projects: false,
      query: null,
      limit: 60,
    })
    expect(await screen.findByRole('heading', { name: 'Memory 1' })).toBeTruthy()
    expect(screen.getByText('What')).toBeTruthy()
    expect(screen.getByText('body 1')).toBeTruthy()
    expect(screen.queryByRole('heading', { name: 'Sessions' })).toBeNull()
    expect(handlerArgs('engram_sessions')).toHaveLength(0)
    const removeProject = screen.getByRole('button', { name: 'Delete project' })
    expect(removeProject.textContent?.trim()).toBe('')
    expect(removeProject.getAttribute('title')).toBe('Delete project')
  })

  it('shows all projects when no folder resolves and offers no project delete there', async () => {
    serveView()
    render(EngramView, { props: { active: true, folder: null } })

    await screen.findByRole('heading', { name: 'Memory 1' })
    expect(handlerArgs('engram_current_project')).toHaveLength(0)
    expect(handlerArgs('engram_observations')[0].query).toMatchObject({
      project: null,
      all_projects: true,
    })
    expect(screen.queryByRole('button', { name: 'Delete project' })).toBeNull()
    expect(screen.queryByRole('heading', { name: 'Sessions' })).toBeNull()
  })

  it('searches on Enter with the search limit and swaps back to recent browsing', async () => {
    serveView({
      current: 'shop',
      observations: (query) =>
        query.query === 'needle'
          ? { items: [observation(9, { title: 'Needle found' })], more: false }
          : { items: [observation(1)], more: false },
    })
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\shop' } })
    await screen.findByRole('heading', { name: 'Memory 1' })

    const search = screen.getByRole('searchbox', { name: 'Search memories' })
    await fireEvent.input(search, { target: { value: 'needle' } })
    await fireEvent.keyDown(search, { key: 'Enter' })

    await screen.findByRole('heading', { name: 'Needle found' })
    expect(handlerArgs('engram_observations').at(-1)?.query).toMatchObject({
      query: 'needle',
      limit: 40,
      project: 'shop',
    })
    expect(screen.queryByRole('button', { name: 'Load older memories' })).toBeNull()
  })

  it('loads older memories by asking for the next page size', async () => {
    serveView({
      observations: (query) =>
        query.limit >= 120
          ? { items: [observation(1), observation(61, { title: 'Memory 61' })], more: false }
          : { items: [observation(1)], more: true },
    })
    render(EngramView, { props: { active: true, folder: null } })

    const older = await screen.findByRole('button', { name: 'Load older memories' })
    await fireEvent.click(older)
    const row = await screen.findByText('Memory 61')
    await fireEvent.click(row)
    await screen.findByRole('heading', { name: 'Memory 61' })
    expect(handlerArgs('engram_observations').at(-1)?.query).toMatchObject({ limit: 120 })
    expect(screen.queryByRole('button', { name: 'Load older memories' })).toBeNull()
  })

  it('deletes a project only from the confirmation and refreshes to All projects', async () => {
    let projects: unknown[] = [...PROJECTS]
    setHandler('engram_projects', () => projects)
    setHandler('engram_current_project', () => 'gentle-desk')
    setHandler('engram_observations', () => ({ items: [observation(1)], more: false }))
    setHandler('engram_delete_project', () => ({ observations: 101, prompts: 954, sessions: 774 }))
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\gentle-desk' } })
    await screen.findByRole('heading', { name: 'Memory 1' })

    await fireEvent.click(screen.getByRole('button', { name: 'Delete project' }))
    const dialog = await screen.findByRole('dialog')
    expect(within(dialog).getByText('Delete project "gentle-desk"?')).toBeTruthy()
    expect(
      within(dialog).getByText(/permanently deletes 101 observations, 954 prompts and 774 sessions/),
    ).toBeTruthy()
    expect(handlerArgs('engram_delete_project')).toHaveLength(0)

    projects = [PROJECTS[1]]
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete project permanently' }))
    await waitFor(() => expect(handlerArgs('engram_delete_project')).toHaveLength(1))
    expect(handlerArgs('engram_delete_project')[0]).toEqual({
      name: 'gentle-desk',
      confirmed: true,
    })
    expect(
      await screen.findByText(
        'Project "gentle-desk" deleted: 101 observations, 954 prompts, 774 sessions.',
      ),
    ).toBeTruthy()
    await waitFor(() =>
      expect((screen.getByRole('combobox', { name: 'Projects' }) as HTMLSelectElement).value).toBe(
        '',
      ),
    )
    expect(handlerArgs('engram_observations').at(-1)?.query).toMatchObject({ all_projects: true })
  })

  it('cancelling the project delete sends nothing', async () => {
    serveView({ current: 'gentle-desk' })
    setHandler('engram_delete_project', () => ({ observations: 0, prompts: 0, sessions: 0 }))
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\gentle-desk' } })
    await screen.findByRole('heading', { name: 'Memory 1' })

    await fireEvent.click(screen.getByRole('button', { name: 'Delete project' }))
    const dialog = await screen.findByRole('dialog')
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }))
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(handlerArgs('engram_delete_project')).toHaveLength(0)
  })

  it('deletes one memory only from the confirmation, sends its id and refreshes', async () => {
    let items = [observation(1), observation(2, { title: 'Memory 2' })]
    setHandler('engram_projects', () => PROJECTS)
    setHandler('engram_current_project', () => 'gentle-desk')
    setHandler('engram_observations', () => ({ items, more: false }))
    setHandler('engram_delete_observation', () => {
      items = items.filter((item) => item.id !== 1)
      return null
    })
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\gentle-desk' } })

    await screen.findByRole('heading', { name: 'Memory 1' })
    const remove = screen.getByRole('button', { name: 'Delete memory "Memory 1"' })
    expect(remove.textContent?.trim()).toBe('')
    expect(remove.getAttribute('title')).toBe('Delete memory "Memory 1"')
    await fireEvent.click(remove)
    const dialog = await screen.findByRole('dialog')
    expect(within(dialog).getByText('Delete memory "Memory 1"?')).toBeTruthy()
    expect(within(dialog).getByText(/permanently deletes this memory/)).toBeTruthy()
    expect(handlerArgs('engram_delete_observation')).toHaveLength(0)

    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete memory permanently' }))
    await waitFor(() => expect(handlerArgs('engram_delete_observation')).toHaveLength(1))
    expect(handlerArgs('engram_delete_observation')[0]).toEqual({ id: 1, confirmed: true })
    expect(await screen.findByText('Memory #1 deleted.')).toBeTruthy()
    expect(await screen.findByRole('heading', { name: 'Memory 2' })).toBeTruthy()
  })

  it('cancelling the memory delete sends nothing', async () => {
    serveView({ current: 'shop' })
    setHandler('engram_delete_observation', () => null)
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\shop' } })
    await screen.findByRole('heading', { name: 'Memory 1' })

    await fireEvent.click(screen.getByRole('button', { name: 'Delete memory "Memory 1"' }))
    const dialog = await screen.findByRole('dialog')
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }))
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(handlerArgs('engram_delete_observation')).toHaveLength(0)
  })

  it('surfaces a CLI refusal when deleting a memory', async () => {
    serveView({ current: 'shop' })
    setHandler('engram_delete_observation', () =>
      Promise.reject({ kind: 'failed', detail: 'engram: observation not found' }),
    )
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\shop' } })
    await screen.findByRole('heading', { name: 'Memory 1' })

    await fireEvent.click(screen.getByRole('button', { name: 'Delete memory "Memory 1"' }))
    const dialog = await screen.findByRole('dialog')
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete memory permanently' }))
    expect(
      await screen.findByText(
        `${engramCopy('en').errors.failed} (engram: observation not found)`,
      ),
    ).toBeTruthy()
    expect(handlerArgs('engram_delete_observation')[0]).toEqual({ id: 1, confirmed: true })
  })

  it('offers the refresh action as an icon button that reloads', async () => {
    serveView({ current: 'gentle-desk' })
    render(EngramView, { props: { active: true, folder: 'C:\\dev\\gentle-desk' } })
    await screen.findByRole('heading', { name: 'Memory 1' })

    const refresh = screen.getByRole('button', { name: 'Refresh' })
    expect(refresh.textContent?.trim()).toBe('')
    expect(refresh.getAttribute('title')).toBe('Refresh')
    const before = handlerArgs('engram_projects').length
    await fireEvent.click(refresh)
    await waitFor(() => expect(handlerArgs('engram_projects').length).toBeGreaterThan(before))
  })

  it('shows the localized unreachable line when Engram is not running', async () => {
    setHandler('engram_projects', () => Promise.reject({ kind: 'unreachable', detail: null }))
    render(EngramView, { props: { active: true, folder: null } })

    const alert = await screen.findByRole('alert')
    expect(alert.textContent).toBe(engramCopy('en').errors.unreachable)
  })
})

// The Engram viewer's state and reads, outside the component's markup. Reads run
// while the modal is active; deletes swap back to the CLI's confirmation result
// and reload projects, observations and sessions.
import { language } from '../i18n/language.svelte'
import type {
  EngramErrorView_Serialize as EngramError,
  EngramObservationView_Serialize as EngramObservation,
  EngramProjectView,
  EngramSessionView_Serialize as EngramSession,
} from '../contract/bindings'
import {
  engramCurrentProject,
  engramDeleteProject,
  engramDeleteSession,
  engramObservations,
  engramProjects,
  engramSessions,
} from './api'
import { engramCopy, type EngramCopy } from './copy'
import type { DeleteTarget } from './target'

export const PAGE = 60

export function createEngramView(folder: () => string | null) {
  const copy = $derived(engramCopy(language.current))

  let projects = $state<EngramProjectView[]>([])
  let selectedProject = $state<string | null>(null)
  let observations = $state<EngramObservation[]>([])
  let selectedId = $state<number | null>(null)
  let query = $state('')
  let appliedQuery = $state('')
  let sessions = $state<EngramSession[]>([])
  let shown = $state(PAGE)
  let more = $state(false)
  let busy = $state(false)
  let error = $state<EngramError | null>(null)
  let actionError = $state<EngramError | null>(null)
  let notice = $state<string | null>(null)
  let generation = 0

  async function loadPage(
    mine: number,
    project: string | null,
    text: string,
    limit: number,
  ): Promise<void> {
    const searching = text.trim() !== ''
    const [page, projectSessions] = await Promise.all([
      engramObservations({
        project,
        all_projects: project === null,
        query: searching ? text : null,
        limit: searching ? 40 : limit,
      }),
      project === null ? Promise.resolve(null) : engramSessions(project),
    ])
    if (mine !== generation) return
    if (!page.ok) {
      error = page.error
      observations = []
      more = false
      sessions = []
      return
    }
    error = null
    observations = page.data.items
    more = page.data.more
    shown = limit
    if (selectedId === null || !observations.some((item) => item.id === selectedId)) {
      selectedId = observations[0]?.id ?? null
    }
    if (project === null) sessions = []
    else if (projectSessions !== null && projectSessions.ok) sessions = projectSessions.data
    else if (projectSessions !== null) actionError = projectSessions.error
  }

  async function loadAll(mine: number, fresh: boolean): Promise<void> {
    busy = true
    const answer = await engramProjects()
    if (mine !== generation) return
    if (!answer.ok) {
      error = answer.error
      projects = []
      observations = []
      sessions = []
      selectedProject = null
      selectedId = null
      busy = false
      return
    }
    projects = answer.data
    if (fresh) {
      let resolved: string | null = null
      const cwd = folder()
      if (cwd !== null) {
        const current = await engramCurrentProject(cwd)
        if (mine !== generation) return
        if (current.ok && current.data !== null && projects.some((p) => p.name === current.data)) {
          resolved = current.data
        }
      }
      selectedProject = resolved
      query = ''
      appliedQuery = ''
      selectedId = null
    } else if (selectedProject !== null && !projects.some((p) => p.name === selectedProject)) {
      selectedProject = null
    }
    await loadPage(mine, selectedProject, appliedQuery, fresh ? PAGE : shown)
    if (mine === generation) busy = false
  }

  async function openView(): Promise<void> {
    const mine = ++generation
    error = null
    actionError = null
    notice = null
    await loadAll(mine, true)
  }

  async function refresh(): Promise<void> {
    const mine = ++generation
    error = null
    actionError = null
    await loadAll(mine, false)
  }

  async function selectProject(next: string | null): Promise<void> {
    selectedProject = next
    selectedId = null
    query = ''
    appliedQuery = ''
    const mine = ++generation
    busy = true
    await loadPage(mine, next, '', PAGE)
    if (mine === generation) busy = false
  }

  async function search(text: string): Promise<void> {
    appliedQuery = text.trim()
    const mine = ++generation
    busy = true
    await loadPage(mine, selectedProject, appliedQuery, PAGE)
    if (mine === generation) busy = false
  }

  async function loadOlder(): Promise<void> {
    const mine = generation
    busy = true
    await loadPage(mine, selectedProject, '', shown + PAGE)
    if (mine === generation) busy = false
  }

  async function confirmDelete(target: DeleteTarget): Promise<void> {
    actionError = null
    notice = null
    if (target.kind === 'project') {
      const answer = await engramDeleteProject(target.name)
      if (!answer.ok) {
        actionError = answer.error
        return
      }
      const { observations: obs, prompts, sessions: sess } = answer.data
      notice = copy.projectDeleted(target.name, obs, prompts, sess)
    } else {
      const answer = await engramDeleteSession(target.id)
      if (!answer.ok) {
        actionError = answer.error
        return
      }
      notice = copy.sessionDeleted(target.id)
    }
    const mine = ++generation
    await loadAll(mine, false)
  }

  function cancel(): void {
    generation += 1
    busy = false
  }

  return {
    get copy(): EngramCopy { return copy },
    get projects(): EngramProjectView[] { return projects },
    get selectedProject(): string | null { return selectedProject },
    get observations(): EngramObservation[] { return observations },
    get selectedId(): number | null { return selectedId },
    get query(): string { return query },
    get appliedQuery(): string { return appliedQuery },
    get sessions(): EngramSession[] { return sessions },
    get more(): boolean { return more },
    get busy(): boolean { return busy },
    get error(): EngramError | null { return error },
    get actionError(): EngramError | null { return actionError },
    get notice(): string | null { return notice },
    openView,
    refresh,
    selectProject,
    search,
    loadOlder,
    selectObservation: (id: number) => (selectedId = id),
    setQuery: (text: string) => (query = text),
    confirmDelete,
    cancel,
  }
}

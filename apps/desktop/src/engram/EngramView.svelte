<script lang="ts">
  // The Engram viewer body: projects with their observations and sessions,
  // read from Engram's local HTTP API while the modal is active. Opening it
  // resolves the foreground folder's project when Engram recognises it, else
  // shows All projects. Deletes go through the CLI and ask for confirmation.
  import { errorLine } from './copy'
  import { createEngramView } from './view.svelte'
  import type { EngramObservationView_Serialize as EngramObservation } from '../contract/bindings'
  import type { DeleteTarget } from './target'
  import ProjectBar from './ProjectBar.svelte'
  import ObservationList from './ObservationList.svelte'
  import ObservationDetail from './ObservationDetail.svelte'
  import DeleteDialog from './DeleteDialog.svelte'

  let { active = false, folder = null }: { active?: boolean; folder?: string | null } = $props()

  const view = createEngramView(() => folder)
  let deleting = $state<DeleteTarget | null>(null)
  let deleteOpen = $state(false)

  function askDeleteProject(): void {
    const name = view.selectedProject
    const counts = view.projects.find((project) => project.name === name)
    if (name === null || counts === undefined) return
    deleting = {
      kind: 'project',
      name,
      observations: counts.observations,
      prompts: counts.prompts,
      sessions: counts.sessions,
    }
    deleteOpen = true
  }

  function askDeleteObservation(observation: EngramObservation): void {
    if (observation.id === null) return
    const title = observation.title.trim() === '' ? `#${observation.id}` : observation.title
    deleting = { kind: 'observation', id: observation.id, title }
    deleteOpen = true
  }

  async function confirmDelete(): Promise<void> {
    if (deleting !== null) await view.confirmDelete(deleting)
  }

  $effect(() => {
    if (!active) return
    void view.openView()
    return () => view.cancel()
  })
</script>

<div class="engram-view">
  <ProjectBar
    copy={view.copy}
    projects={view.projects}
    selected={view.selectedProject}
    busy={view.busy}
    onSelect={(next) => void view.selectProject(next)}
    onRefresh={() => void view.refresh()}
    onDeleteProject={askDeleteProject}
  />
  {#if view.error !== null}
    <p class="engram-line err" role="alert">{errorLine(view.copy, view.error)}</p>
  {/if}
  {#if view.actionError !== null}
    <p class="engram-line err" role="alert">{errorLine(view.copy, view.actionError)}</p>
  {/if}
  {#if view.notice !== null}
    <p class="engram-line ok" role="status">{view.notice}</p>
  {/if}
  {#if view.projects.length === 0 && view.error === null}
    <p class="engram-empty">{view.busy ? view.copy.reading : view.copy.noProjects}</p>
  {:else}
    <div class="engram-main">
      <ObservationList
        copy={view.copy}
        items={view.observations}
        selectedId={view.selectedId}
        busy={view.busy}
        more={view.more}
        searching={view.appliedQuery !== ''}
        query={view.query}
        onSelect={view.selectObservation}
        onQuery={view.setQuery}
        onSearch={(text) => void view.search(text)}
        onLoadOlder={() => void view.loadOlder()}
      />
      <ObservationDetail
        copy={view.copy}
        observation={view.observations.find((item) => item.id === view.selectedId) ?? null}
        onDelete={askDeleteObservation}
      />
    </div>
  {/if}
  <DeleteDialog bind:open={deleteOpen} copy={view.copy} target={deleting} onDelete={confirmDelete} />
</div>

<style>
  .engram-view {
    display: flex;
    flex-direction: column;
    min-height: 0;
    flex: 1;
    overflow: auto;
  }
  .engram-main {
    display: grid;
    grid-template-columns: minmax(260px, 40%) minmax(0, 1fr);
    min-height: 260px;
    flex: 1;
    overflow: auto;
  }
  .engram-line {
    margin: 0;
    padding: 6px 16px;
    font-size: 12.5px;
  }
  .engram-line.err {
    color: var(--danger);
  }
  .engram-line.ok {
    color: var(--muted);
  }
  .engram-empty {
    margin: 12px 16px;
    font-size: 12.5px;
    color: var(--muted);
  }
</style>

<script lang="ts">
  // The Engram project chooser: one select with All projects plus every known
  // project and its totals, the project's Delete action and the refresh button.
  import Icon from '../icons/Icon.svelte'
  import type { EngramProjectView } from '../contract/bindings'
  import type { EngramCopy } from './copy'

  let {
    copy,
    projects,
    selected,
    busy,
    onSelect,
    onRefresh,
    onDeleteProject,
  }: {
    copy: EngramCopy
    projects: EngramProjectView[]
    selected: string | null
    busy: boolean
    onSelect: (project: string | null) => void
    onRefresh: () => void
    onDeleteProject: () => void
  } = $props()

  let chosen = $state('')

  $effect(() => {
    chosen = selected ?? ''
  })

  function changed(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value
    chosen = value
    onSelect(value === '' ? null : value)
  }
</script>

<div class="engram-bar">
  <select bind:value={chosen} onchange={changed} aria-label={copy.projects}>
    <option value="">{copy.allProjects}</option>
    {#each projects as project (project.name)}
      <option value={project.name}>
        {copy.projectOption(project.name, project.observations, project.sessions)}
      </option>
    {/each}
  </select>
  {#if selected !== null}
    <button
      class="ic danger"
      type="button"
      aria-label={copy.deleteProject}
      title={copy.deleteProject}
      onclick={onDeleteProject}
    >
      <Icon name="trash" size={16} />
    </button>
  {/if}
  <button
    class="ic"
    type="button"
    disabled={busy}
    aria-label={copy.refresh}
    title={copy.refresh}
    onclick={onRefresh}
  >
    <Icon name="restart" size={16} />
  </button>
</div>

<style>
  .engram-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
  }
  select {
    flex: 1;
    min-width: 0;
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 5px 8px;
    background: var(--surface2);
    color: var(--text);
    font-size: 13px;
  }
  .ic:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>

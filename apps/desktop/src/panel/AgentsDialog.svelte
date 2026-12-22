<script lang="ts">
  // The Agents modal (shell-rail-pickers-modal T4; gentle-shell-gpui's modal):
  // one wide modal with two tabs - Agentes and Trabajos, never Actividad. The
  // left table lists the chat's helpers with their clocks and counts; the right
  // pane shows the selected agent's cards (model, cost, time, turns, tools),
  // usage tokens, reasoning effort and last step. Rich per-agent fields come from
  // the child's snapshot `agents` section (panel.agent_details), matched by id.
  import type {
    HelperRowView_Serialize as HelperRow,
    HelpersView_Serialize as Helpers,
    PanelAgentClockView_Serialize as AgentClock,
    PanelJobView_Serialize as Job,
    PanelView_Serialize as PanelView,
  } from '../contract/bindings'
  import { dispatchIntent } from '../bridge'
  import ViewModal from '../dialogs/ViewModal.svelte'
  import { language } from '../i18n/language.svelte'
  import { agentsCopy } from './agents-copy'
  import AgentsDialogActivity from './AgentsDialogActivity.svelte'
  import AgentsDialogFooter from './AgentsDialogFooter.svelte'
  import AgentsDialogHeader from './AgentsDialogHeader.svelte'
  import AgentsDialogJobs from './AgentsDialogJobs.svelte'
  import AgentsDialogTable from './AgentsDialogTable.svelte'
  import { filterTasks, type AgentsFilter } from './agents-filter'

  let {
    open = $bindable(false),
    helpers = null,
    panel = null,
    onClose = () => {},
    focusJob = null,
    focusActivity = null,
    helperThread = null,
    onSelectHelper = () => {},
  }: {
    /** Whether the modal is open; the shell owns it. */
    open?: boolean
    /** The chat's helpers, as Rust pushes them. */
    helpers?: Helpers | null
    /** The foreground chat's panel snapshot, carrying the rich agents section. */
    panel?: PanelView | null
    /** Called once the modal asks to close. */
    onClose?: () => void
    /** The job to open when the modal is asked to show a job detail. */
    focusJob?: string | null
    /** The helper whose activity tab opens with the modal. */
    focusActivity?: string | null
    /** The selected helper's thread, shown as its activity in the detail pane. */
    helperThread?: import('../contract/bindings').HelperThreadView | null
    onSelectHelper?: (id: string) => void
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  const tasks = $derived<HelperRow[]>(helpers?.tasks ?? [])
  const jobs = $derived<Job[]>(panel?.jobs?.jobs ?? [])
  const detailItems = $derived(panel?.agent_details?.items ?? [])
  const clocks = $derived<AgentClock[]>(panel?.agents ?? [])

  let tab = $state<'agents' | 'activity' | 'jobs'>('agents')
  let selectedId = $state<string | null>(null)
  let selectedJobId = $state<string | null>(null)
  let filter = $state<AgentsFilter>('all')
  const visibleTasks = $derived(filterTasks(tasks, filter))
  const selectedTask = $derived(tasks.find((task) => task.id === selectedId) ?? null)

  // Each opening starts on the agents list unless a job was clicked from the
  // composer's jobs popover, which opens the Jobs tab with that job selected.
  let wasOpen = false
  let lastFocus: string | null = null
  let focus: string | null = null
  $effect(() => {
    if (open && !wasOpen) {
      tab = focusActivity !== null ? 'activity' : focusJob === null ? 'agents' : 'jobs'
      selectedId = focusActivity
      selectedJobId = focusJob
    }
    if (open && focusJob !== null && focusJob !== lastFocus) {
      tab = 'jobs'
      selectedJobId = focusJob
    }
    if (open && focusActivity !== null && focusActivity !== focus) {
      tab = 'activity'
      selectedId = focusActivity
      focus = focusActivity
    }
    wasOpen = open
    lastFocus = focusJob
  })

  // Keep a valid selection: the chosen agent if it is still listed, else the
  // first one (running ones come first from the child).
  $effect(() => {
    if (visibleTasks.length === 0) {
      selectedId = null
      return
    }
    if (selectedId === null || !visibleTasks.some((task) => task.id === selectedId)) {
      selectedId = visibleTasks[0].id
    }
  })

  // Ask for the selected agent's thread so the detail pane shows what it is doing.
  let askedAgent: string | null = null
  $effect(() => {
    if (!open) {
      askedAgent = null
      return
    }
    if (tab === 'jobs' || selectedId === null || selectedId === askedAgent) return
    askedAgent = selectedId
    onSelectHelper(selectedId)
  })

  /** A clock that ticks while the modal shows something running. */
  let now = $state(Date.now())
  const ticking = $derived(
    open &&
      (tasks.some((task) => task.status === 'Running' || task.status === 'Waiting') ||
        jobs.some((job) => job.status === 'running')),
  )
  $effect(() => {
    if (!ticking) return
    now = Date.now()
    const timer = setInterval(() => {
      now = Date.now()
    }, 1000)
    return () => clearInterval(timer)
  })

  const totalTurns = $derived(tasks.reduce((sum, task) => sum + task.turns, 0))
  const totalTools = $derived(tasks.reduce((sum, task) => sum + task.tool_calls, 0))
  const summary = $derived(
    copy.summary(helpers?.running ?? 0, helpers?.waiting ?? 0, helpers?.queued ?? 0, helpers?.finished ?? 0, totalTurns, totalTools)
      .split(' \u00b7 ')
      .filter((part) => !part.startsWith('0 '))
      .join(' \u00b7 '),
  )

  function close(): void {
    open = false
    onClose()
  }

  function stopSelected(): void {
    // Detener is agent-only; from Trabajos it never asks to stop an agent.
    if (tab === 'jobs' || selectedTask === null || selectedTask.status !== 'Running') return
    void dispatchIntent({ type: 'StopHelper', data: { helper_id: selectedTask.id } })
  }
</script>

<ViewModal
  bind:open
  title={copy.title}
  titleName={copy.title}
  closeLabel={copy.close}
  bare
  agentsWide
  onClose={close}
>
  <div class="agents-modal">
    <AgentsDialogHeader {summary} {tab} onTab={(next) => (tab = next)} onClose={close} />

    {#if tab === 'agents'}
      {#if visibleTasks.length === 0}
        <p class="ag-empty">{tasks.length === 0 ? copy.emptyAgents : copy.emptyFiltered}</p>
      {:else}
        <AgentsDialogTable
          tasks={visibleTasks}
          {detailItems}
          {selectedId}
          {clocks}
          {now}
          onSelect={(id) => {
            selectedId = id
            tab = 'activity'
          }}
        />
      {/if}
    {:else if tab === 'activity'}
      {#if visibleTasks.length === 0}
        <p class="ag-empty">{tasks.length === 0 ? copy.emptyAgents : copy.emptyFiltered}</p>
      {:else}
        <AgentsDialogActivity
          tasks={visibleTasks}
          {detailItems}
          {selectedId}
          {clocks}
          {now}
          thread={helperThread !== null && helperThread.id === selectedId ? helperThread : null}
        />
      {/if}
    {:else}
      {#if jobs.length === 0}
        <p class="ag-empty">{copy.emptyJobs}</p>
      {:else}
        <AgentsDialogJobs
          {jobs}
          {now}
          selectedId={selectedJobId}
          output={panel?.job_output ?? null}
          canCancel={panel?.jobs_can_cancel === true}
          onSelect={(id) => (selectedJobId = id)}
        />
      {/if}
    {/if}
    <AgentsDialogFooter
      selected={selectedTask}
      {filter}
      {tab}
      onStop={stopSelected}
      onFilter={(next) => (filter = next)}
      onBack={() => (tab = 'agents')}
      onClose={close}
    />
  </div>
</ViewModal>



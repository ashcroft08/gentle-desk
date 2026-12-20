<script lang="ts">
  // The status panel beside the chat (status-panel S1): one column, five sections,
  // each drawn by the component that owns it. The panel keeps which section is
  // open and nothing else - no storage, no shortcut (S9) - and the shell mounts it
  // only while the chat is open and the header's icon says so (S3).
  import type {
    BranchView,
    FolderView,
    HelpersView_Serialize as Helpers,
    PanelView_Serialize as PanelView,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import AgentsTab from './AgentsTab.svelte'
  import ChangesTab from './ChangesTab.svelte'
  import JobsTab from './JobsTab.svelte'
  import PanelTabs from './PanelTabs.svelte'
  import ReviewTab from './ReviewTab.svelte'
  import TasksTab from './TasksTab.svelte'
  import { startTicking } from './clock'
  import { panelCopy } from './copy'
  import { PANEL_BODY_IDS, PANEL_TABS, PANEL_TAB_IDS, type PanelTab } from './tabs'

  let {
    panel = null,
    helpers = null,
    selected = null,
    folder = null,
    branch = null,
    openFile = null,
    refreshToken = 0,
    fixed = undefined,
    onShowChat = () => {},
    onOpenFile = () => {},
  }: {
    /** The four sections the foreground chat's child answered (S4-S7). */
    panel?: PanelView | null
    /** That chat's helpers, which the Agents section draws (S2). */
    helpers?: Helpers | null
    /** The agent whose thread is open, so its card stays pressed (S12). */
    selected?: string | null
    /** The foreground chat's folder: the Cambios explorer's workspace root. */
    folder?: FolderView | null
    /** That folder's git branch: the Cambios footer (changes-tree-viewer S1). */
    branch?: BranchView | null
    /** The file open in the preview drawer, highlighted in the tree. */
    openFile?: string | null
    /** Bumped by the shell on focus and after saves to reload the file tree. */
    refreshToken?: number
    /** The shell's switch to the chat, where a thread is drawn (S2, S12). */
    onShowChat?: () => void
    /** A workspace file was picked in Cambios: the shell opens its preview. */
    onOpenFile?: (path: string, line?: number) => void
    /** When the right rail owns the navigation, the one section to draw (with no
     * tablist); absent keeps the panel's own tabs for the legacy layout. */
    fixed?: PanelTab
  } = $props()

  /** The panel's own words in the language the app holds (0.2.0, S3, D4). */
  const copy = $derived(panelCopy(language.current))

  // The approved artboard opens on the agents; a click moves it from there.
  let tab = $state<PanelTab>('agents')
  const activeTab = $derived(fixed ?? tab)

  // ONE clock for every label that moves (S10): a running agent's time and a
  // running job's time read this same `now`. The interval exists only while
  // something is actually running, so an idle panel wakes nobody.
  let now = $state(Date.now())

  /** Whether any label on this panel can move: a thing that started and has not ended. */
  const ticking = $derived(
    (panel?.agents ?? []).some(
      (clock) => clock.started_at !== null && clock.ended_at === null,
    ) ||
      (panel?.jobs?.jobs ?? []).some((job) => job.started_at !== null && job.ended_at === null),
  )

  $effect(() => {
    if (!ticking) return
    now = Date.now()
    return startTicking((at) => {
      now = at
    })
  })
</script>

<aside class="sp-panel" aria-label={copy.label}>
  {#if fixed === undefined}
    <PanelTabs {tab} {panel} {helpers} onSelect={(next) => (tab = next)} />
  {/if}
  <!-- Every body stays mounted, one `hidden`, as the chat's views do: each tab's
       `aria-controls` names an element that is really there, and a section that
       arrives keeps its place while another is read. -->
  {#each PANEL_TABS as item (item)}
    <div
      class="sp-body"
      role="tabpanel"
      id={PANEL_BODY_IDS[item]}
      aria-labelledby={PANEL_TAB_IDS[item]}
      hidden={activeTab !== item}
    >
      {#if item === 'changes'}
        <ChangesTab {panel} {folder} {branch} openPath={openFile} {refreshToken} {onOpenFile} />
      {:else if item === 'tasks'}
        <TasksTab {panel} />
      {:else if item === 'agents'}
        <AgentsTab
          {helpers}
          clocks={panel?.agents ?? null}
          {now}
          {selected}
          {onShowChat}
        />
      {:else if item === 'jobs'}
        <JobsTab {panel} {now} />
      {:else}
        <ReviewTab {panel} />
      {/if}
    </div>
  {/each}
</aside>

<style>
  /* 01-panel.html's `.panel`: the third column of the window - its own surface, a
     divider on the chat's side, and each body scrolling under the tablist. */
  .sp-panel {
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--surface);
    border-left: 1px solid var(--border);
  }

  .sp-body {
    flex: 1 1 0;
    min-height: 0;
    padding: 14px 14px 20px;
    overflow: auto;
  }
</style>

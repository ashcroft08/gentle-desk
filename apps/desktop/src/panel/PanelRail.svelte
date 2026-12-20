<script lang="ts">
  // The vertical navigation rail on the right edge (shell-rail-pickers-modal T5;
  // gentle-shell-gpui's activity rail): the arrow toggles the right panel, the
  // Files / Review / Tasks buttons switch its view, Agents opens the Agents
  // modal, Usage and Profile open their modals, and Engram and Settings live at
  // the bottom. Settings and Engram moved here from the sidebar footer.
  import type { IconName } from '../icons/shapes'
  import { language } from '../i18n/language.svelte'
  import RailButton from './RailButton.svelte'
  import { railCopy } from './rail-copy'
  import { chatCopy } from '../chat/copy'
  import { sidebarCopy } from '../sidebar/copy'
  import { settingsCopy } from '../settings/copy'

  export type RailPanelView = 'files' | 'review' | 'tasks' | 'terminal'

  let {
    chatOpen = false,
    panelOpen = false,
    view = 'files',
    usageOpen = false,
    profileOpen = false,
    agentsOpen = false,
    onTogglePanel = () => {},
    onSelectView = () => {},
    onOpenAgents = () => {},
    onToggleUsage = () => {},
    onToggleProfile = () => {},
    onOpenEngram = () => {},
    onOpenSettings = () => {},
    settingsWaiting = false,
  }: {
    /** Whether a chat is open: view buttons need one. */
    chatOpen?: boolean
    /** Whether the right panel is shown. */
    panelOpen?: boolean
    /** Which right-panel view is selected. */
    view?: RailPanelView
    usageOpen?: boolean
    profileOpen?: boolean
    agentsOpen?: boolean
    onTogglePanel?: () => void
    onSelectView?: (view: RailPanelView) => void
    onOpenAgents?: () => void
    onToggleUsage?: () => void
    onToggleProfile?: () => void
    onOpenEngram?: () => void
    onOpenSettings?: () => void
    /** Whether a terminal-updated row is behind: the Settings dot comes here. */
    settingsWaiting?: boolean
  } = $props()

  const copy = $derived(railCopy(language.current))
  const chatWords = $derived(chatCopy(language.current))
  const settingsLabel = $derived(
    settingsWaiting
      ? sidebarCopy(language.current).updateWaiting(settingsCopy(language.current).settings)
      : settingsCopy(language.current).settings,
  )

  const views: { view: RailPanelView; icon: IconName; label: string }[] = $derived([
    { view: 'files', icon: 'files', label: copy.files },
    { view: 'review', icon: 'shield', label: copy.review },
    { view: 'tasks', icon: 'list-checks', label: copy.tasks },
    { view: 'terminal', icon: 'terminal', label: copy.terminal },
  ])
</script>

<nav class="panel-rail" aria-label={copy.label}>
  <div class="rail-group">
    {#if chatOpen}
      <RailButton
        icon="panel-right-arrow"
        label={panelOpen ? copy.hidePanel : copy.showPanel}
        pressed={panelOpen}
        rail="panel"
        arrowClosed={!panelOpen}
        onClick={onTogglePanel}
      />
    {/if}
    {#each views as entry (entry.view)}
      {#if chatOpen}
        <RailButton
          icon={entry.icon}
          label={entry.label}
          on={panelOpen && view === entry.view}
          pressed={panelOpen && view === entry.view}
          rail={entry.view}
          onClick={() => onSelectView(entry.view)}
        />
      {/if}
    {/each}
    {#if chatOpen}
      <RailButton
        icon="users"
        label={copy.agents}
        on={agentsOpen}
        hasPopup="dialog"
        expanded={agentsOpen}
        rail="agents"
        onClick={onOpenAgents}
      />
      <RailButton
        icon="gauge"
        label={usageOpen ? chatWords.usageBack : copy.usage}
        title={usageOpen ? chatWords.usageBack : copy.usage}
        on={usageOpen}
        pressed={usageOpen}
        tip={usageOpen ? chatWords.usageBack : copy.usage}
        viewToggle="usage"
        rail="usage"
        onClick={onToggleUsage}
      />
      <RailButton
        icon="user"
        label={copy.profile}
        on={profileOpen}
        pressed={profileOpen}
        viewToggle="profile"
        rail="profile"
        onClick={onToggleProfile}
      />
    {/if}
  </div>
  <div class="rail-spacer"></div>
  <div class="rail-group bottom">
    <RailButton icon="brain" label={copy.engram} rail="engram" onClick={onOpenEngram} />
    <RailButton
      icon="settings"
      label={settingsLabel}
      rail="settings"
      dot={settingsWaiting}
      onClick={onOpenSettings}
    />
  </div>
</nav>

<style>
  .panel-rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 44px;
    min-height: 0;
    padding: 8px 0;
    background: var(--surface);
    border-left: 1px solid var(--border);
  }

  .rail-group {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }

  .rail-group.bottom {
    padding-top: 8px;
    border-top: 1px solid var(--border);
    width: 24px;
  }

  .rail-spacer {
    flex: 1;
  }
</style>

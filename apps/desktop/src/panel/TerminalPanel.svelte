<script lang="ts">
  // The right-panel Terminal view (embedded-terminal T2, S3): multiple tabs,
  // each one its own real shell in the workspace folder. Hidden tabs stay
  // mounted so their xterm and PTY keep running; the shell session outlives a
  // folded panel or a view switch because the store lives at the app level.
  import type { TerminalPrefsView, TerminalShellView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { DEFAULT_TERMINAL_PREFS } from '../settings/prefs'
  import TerminalInstance from './TerminalInstance.svelte'
  import TerminalTabStrip from './TerminalTabStrip.svelte'
  import { terminalCopy } from './terminal-copy'
  import type { TerminalState } from './terminal-state.svelte'
  import type { TerminalTab } from './terminal-model'

  let {
    terminals,
    folder = null,
    hidden = false,
    prefs = DEFAULT_TERMINAL_PREFS,
  }: {
    terminals: TerminalState
    /** The foreground workspace folder each new shell opens in. */
    folder?: string | null
    /** Whether the rail shows another view or the panel is folded. */
    hidden?: boolean
    /** The live Terminal preferences the settings pane changes (T2). */
    prefs?: TerminalPrefsView
  } = $props()

  /**
   * The shell a new tab starts, or `null` for Auto: the bridge omits the field
   * for Auto, so a run that never chose keeps the previous request shape.
   */
  const shell = $derived<TerminalShellView | null>(prefs.shell === 'auto' ? null : prefs.shell)

  const copy = $derived(terminalCopy(language.current))
  const tabs = $derived(terminals.state.tabs)
  const activeId = $derived(terminals.state.activeId)
  const active = $derived(tabs.find((tab) => tab.id === activeId) ?? null)
  let localError = $state('')

  $effect(() => {
    void activeId
    localError = ''
  })

  async function add(): Promise<void> {
    localError = ''
    const outcome = await terminals.addTab(folder, shell)
    if (!outcome.ok && outcome.error === 'no-folder') localError = copy.noFolder
  }

  async function restart(tab: TerminalTab): Promise<void> {
    localError = ''
    const error = await terminals.restartTab(tab.id, folder, shell)
    if (error === 'no-folder') localError = copy.noFolder
  }
</script>

<aside class="sp-panel tp-panel" aria-label={copy.label} hidden={hidden}>
  <TerminalTabStrip
    {tabs}
    {activeId}
    {copy}
    onSelect={(id) => terminals.selectTab(id)}
    onClose={(id) => terminals.closeTab(id)}
    onAdd={() => void add()}
  />
  {#if localError !== ''}
    <p class="tp-error tp-local-error" role="alert">{localError}</p>
  {/if}
  {#if tabs.length === 0}
    <div class="tp-body tp-body-empty">
      <p class="tp-empty">{copy.noTabs}</p>
    </div>
  {:else}
    <div class="tp-terminals">
      {#each tabs as tab, index (tab.id)}
        {@const visible = tab.id === activeId && !hidden}
        <div
          class="tp-session"
          role="tabpanel"
          aria-label={copy.tabDefault(index + 1)}
          hidden={!visible}
        >
          {#if tab.error !== null}
            <p class="tp-error" role="alert">{tab.error}</p>
          {/if}
          <TerminalInstance
            {terminals}
            {prefs}
            sessionId={tab.id}
            generation={tab.generation}
            active={visible}
          />
        </div>
      {/each}
    </div>
    {#if active !== null}
      <div class="tp-meta">
        <span class="tp-status" data-status={active.status}>{copy.status[active.status]}</span>
        {#if active.exitCode !== null}
          <span class="tp-exit">{copy.exitCode(active.exitCode)}</span>
        {/if}
        {#if active.status === 'exited' || active.status === 'failed'}
          <button type="button" class="tp-btn" onclick={() => void restart(active)}>
            {copy.restart}
          </button>
        {/if}
      </div>
    {/if}
  {/if}
</aside>

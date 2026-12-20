<script lang="ts">
  // The right-panel Run view (embedded-run-panel T2, S3): multiple tabs of
  // non-interactive shell commands, each with its own command input, Run /
  // Restart / Stop, live stdout/stderr output, exit code and elapsed time.
  // Only the active tab's output is rendered; output and history are bounded.
  import { language } from '../i18n/language.svelte'
  import { startTicking } from './clock'
  import { elapsed } from './format'
  import RunTabStrip from './RunTabStrip.svelte'
  import { runCopy } from './run-copy'
  import type { RunState } from './run-state.svelte'
  import type { RunTab } from './run-model'

  let {
    runs,
    folder = null,
  }: {
    runs: RunState
    /** The foreground workspace folder the command runs in. */
    folder?: string | null
  } = $props()

  const copy = $derived(runCopy(language.current))
  const tabs = $derived(runs.state.tabs)
  const active = $derived(tabs.find((tab) => tab.id === runs.state.activeId) ?? null)
  const history = $derived(runs.historyFor(folder))
  const anyRunning = $derived(tabs.some((tab) => tab.status === 'running'))
  const hasFolder = $derived(folder !== null && folder !== '')
  let now = $state(Date.now())
  let localError = $state('')

  $effect(() => {
    if (!anyRunning) return
    now = Date.now()
    return startTicking((at) => {
      now = at
    })
  })

  $effect(() => {
    void runs.state.activeId
    localError = ''
  })

  function titleOf(tab: RunTab): string {
    const index = tabs.findIndex((entry) => entry.id === tab.id)
    return tab.title === '' ? copy.tabDefault(index + 1) : tab.title
  }

  function took(tab: RunTab): string | null {
    if (tab.status === 'running' && tab.startedAt !== null) {
      return elapsed(Math.max(0, now - tab.startedAt))
    }
    return tab.elapsedMs === null ? null : elapsed(tab.elapsedMs)
  }

  async function submit(tab: RunTab): Promise<void> {
    localError = ''
    if (!hasFolder) {
      localError = copy.noFolder
      return
    }
    if (tab.command.trim() === '') {
      localError = copy.noCommand
      return
    }
    const error = await runs.runTab(tab.id, folder)
    if (error === 'no-folder') localError = copy.noFolder
    else if (error === 'empty-command') localError = copy.noCommand
  }

  function pickHistory(command: string, tab: RunTab): void {
    localError = ''
    runs.setCommand(tab.id, command)
  }
</script>

<aside class="sp-panel rp-panel" aria-label={copy.label}>
  <RunTabStrip {runs} onSelect={(id) => runs.selectTab(id)} onClose={(id) => runs.closeTab(id)} />
  {#if active === null}
    <div class="rp-body"><p class="rp-empty">{copy.noTabs}</p></div>
  {:else}
    {@const tab = active}
    <div class="rp-body" role="tabpanel" aria-label={titleOf(tab)}>
      <form class="rp-form" onsubmit={(event) => { event.preventDefault(); void submit(tab) }}>
        <label class="rp-sr" for={`rp-command-${tab.id}`}>{copy.commandLabel}</label>
        <input
          id={`rp-command-${tab.id}`}
          class="rp-input"
          aria-label={copy.commandLabel}
          placeholder={copy.commandPlaceholder}
          value={tab.command}
          oninput={(event) => runs.setCommand(tab.id, event.currentTarget.value)}
        />
        <div class="rp-actions">
          {#if tab.status === 'running'}
            <button type="button" class="rp-btn" onclick={() => void runs.stopTab(tab.id)}>{copy.stop}</button>
          {:else if tab.status === 'idle'}
            <button type="submit" class="rp-btn rp-primary">{copy.run}</button>
          {:else}
            <button type="submit" class="rp-btn rp-primary">{copy.restart}</button>
          {/if}
        </div>
      </form>
      {#if !hasFolder}
        <p class="rp-empty rp-no-folder">{copy.noFolder}</p>
      {/if}
      {#if localError !== ''}
        <p class="rp-error" role="alert">{localError}</p>
      {/if}
      {#if tab.error !== null}
        <p class="rp-error" role="alert">{tab.error}</p>
      {:else if tab.timedOut}
        <p class="rp-error" role="alert">{copy.timedOut}</p>
      {/if}
      {#if hasFolder && history.length > 0}
        <div class="rp-history">
          <p class="rp-history-title">{copy.history}</p>
          <div class="rp-history-list">
            {#each history as item (item)}
              <button type="button" class="rp-history-item" onclick={() => pickHistory(item, tab)}>{item}</button>
            {/each}
          </div>
        </div>
      {/if}
      <div class="rp-meta">
        <span class="rp-status" data-status={tab.status}>{copy.status[tab.status]}</span>
        {#if tab.exitCode !== null}
          <span class="rp-exit">{copy.exitCode(tab.exitCode)}</span>
        {/if}
        {#if took(tab) !== null}
          <span class="rp-elapsed">{took(tab)}</span>
        {/if}
        {#if tab.truncated}
          <span class="rp-truncated">{copy.truncated}</span>
        {/if}
      </div>
      <pre class="rp-output" aria-label={copy.outputLabel}>
        {#if tab.lines.length === 0}
          <span class="rp-empty-output">{copy.emptyOutput}</span>
        {:else}
          {#each tab.lines as line (line.id)}
            <span class="rp-line" class:rp-stderr={line.stream === 'stderr'} data-stream={line.stream}>{line.text}</span>
          {/each}
        {/if}
      </pre>
    </div>
  {/if}
  {#if anyRunning}
    <div class="rp-foot">
      <button type="button" class="rp-btn" onclick={() => runs.stopAll()}>{copy.stopAll}</button>
    </div>
  {/if}
</aside>

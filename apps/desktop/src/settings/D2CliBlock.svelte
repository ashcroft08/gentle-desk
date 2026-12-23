<script lang="ts">
  // The optional D2 CLI card of the General pane (odd/tasks/diagram-tool.md, T4):
  // the probe's state and version, the install command of this machine's OS
  // (Rust decides it; the probe's view carries it), and the two actions.
  // Reading is a bounded `d2 version`; installing runs that command IN-APP
  // with captured output into the shared update_run slice, drawn as the same
  // bash block Updates uses - never a terminal window, never automatic.
  import { onMount, untrack } from 'svelte'
  import { d2CliStatus, dispatchIntent } from '../bridge'
  import type {
    D2CliView_Serialize as D2CliView,
    ToolState,
    UpdateRunView_Serialize as UpdateRunView,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { d2CliCopy } from './d2-cli-copy'
  import UpdateRunBlock from './UpdateRunBlock.svelte'
  import { updatesCopy } from './updates-copy'

  let { updateRun = null }: { updateRun?: UpdateRunView | null } = $props()

  const copy = $derived(d2CliCopy(language.current))
  const runCopy = $derived(updatesCopy(language.current))
  const installRun = $derived(
    updateRun !== null && updateRun.action === 'InstallD2' ? updateRun : null,
  )
  let view = $state<D2CliView | null>(null)
  let checking = $state(false)
  let queued = false
  /** Whether this card saw the install run while it was in flight. */
  let seenRunning = false

  const TONE: Record<ToolState, string> = {
    Installed: 'ok',
    Missing: 'quiet',
    Unreadable: 'bad',
  }

  async function refresh(): Promise<void> {
    if (checking) {
      queued = true
      return
    }
    checking = true
    try {
      const answer = await d2CliStatus()
      view = answer ?? { state: 'Unreadable', version: null, command: '' }
    } finally {
      checking = false
      if (queued) {
        queued = false
        void refresh()
      }
    }
  }

  /** Starts the in-app install run; the bash block below streams its output. */
  function install(): void {
    if (installRun?.running === true) return
    void dispatchIntent({ type: 'RunUpdateAction', data: { action: 'InstallD2' } })
  }

  function stop(): void {
    void dispatchIntent({ type: 'StopUpdateRun' })
  }

  function clear(): void {
    void dispatchIntent({ type: 'ClearUpdateRun' })
  }

  onMount(() => {
    void refresh()
  })

  // When a run this card watched ends successfully, probe again so the card
  // flips to Installed without the user pressing Recheck D2.
  $effect(() => {
    const run = installRun
    if (run === null) {
      seenRunning = false
      return
    }
    if (run.running) {
      seenRunning = true
      return
    }
    if (!seenRunning) return
    seenRunning = false
    if (run.error === null && (run.exit_code === null || run.exit_code === 0)) {
      untrack(() => {
        void refresh()
      })
    }
  })
</script>

<section class="d2cl" aria-label={copy.title}>
  <div class="d2cl-head">
    <span class="d2cl-title">{copy.title}</span>
    {#if view === null}
      <span class="d2cl-state">{copy.checking}</span>
    {:else}
      <span class="tag {TONE[view.state]}">{copy.state[view.state]}</span>
    {/if}
  </div>
  {#if view !== null && view.version !== null}
    <p class="d2cl-ver">{view.version}</p>
  {/if}
  <p class="d2cl-hint">{copy.hint}</p>
  {#if view !== null && view.command !== ''}
    <code class="d2cl-cmd">{view.command}</code>
  {/if}
  <div class="d2cl-acts">
    {#if view !== null && view.state !== 'Installed'}
      <button
        class="btn accent"
        type="button"
        disabled={checking || installRun?.running === true}
        onclick={install}>{copy.install}</button
      >
    {/if}
    <button class="btn" type="button" disabled={checking} onclick={() => void refresh()}
      >{copy.recheck}</button
    >
  </div>
  {#if view !== null && view.state !== 'Installed'}
    <p class="d2cl-note">{copy.consent}</p>
  {/if}
  {#if installRun !== null}
    <UpdateRunBlock run={installRun} copy={runCopy} onStop={stop} onClear={clear} />
  {/if}
</section>

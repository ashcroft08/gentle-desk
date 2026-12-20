<script lang="ts">
  // The Packages section: the user types a pi package line, Rust rewrites the
  // leading pi to gentle-shell, validates the subcommand and streams the bash
  // output into the same UpdateRunBlock the Updates pane uses.
  import type { UpdateRunView_Serialize as UpdateRunView } from '../contract/bindings'
  import { dispatchIntent, runPackageInstall } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import { packagesCopy } from './packages-copy'
  import { updatesCopy } from './updates-copy'
  import UpdateRunBlock from './UpdateRunBlock.svelte'

  let { updateRun = null }: { updateRun?: UpdateRunView | null } = $props()

  const copy = $derived(packagesCopy(language.current))
  const runCopy = $derived(updatesCopy(language.current))
  const run = $derived(
    updateRun !== null && updateRun.action === 'InstallPackage' ? updateRun : null,
  )
  const running = $derived(run?.running === true)

  let line = $state('')
  let error = $state<string | null>(null)
  let busy = $state(false)

  async function submit(event: Event): Promise<void> {
    event.preventDefault()
    if (running || busy || line.trim() === '') return
    busy = true
    const rejected = await runPackageInstall(line.trim())
    busy = false
    error = rejected
    if (rejected === null) line = ''
  }

  function stop(): void {
    void dispatchIntent({ type: 'StopUpdateRun' })
  }

  function clear(): void {
    void dispatchIntent({ type: 'ClearUpdateRun' })
  }
</script>

<div class="pkg">
  <form class="pkg-card" onsubmit={submit}>
    <label class="pane-label" for="pkg-line">{copy.label}</label>
    <div class="pkg-row">
      <span class="pkg-prompt" aria-hidden="true">$</span>
      <input
        id="pkg-line"
        class="pkg-input"
        type="text"
        spellcheck="false"
        autocomplete="off"
        placeholder={copy.placeholder}
        bind:value={line}
        disabled={running}
      />
      <button
        class="btn accent pkg-go"
        type="submit"
        id="settings-control-packages-install"
        disabled={running || busy || line.trim() === ''}
      >{copy.install}</button>
    </div>
    <p class="pkg-hint">{running ? copy.running : copy.submitHint}</p>
    <p class="pkg-example">{copy.example}</p>
    {#if error !== null}
      <p class="pkg-err" role="alert">{error}</p>
    {/if}
  </form>

  {#if run !== null}
    <div class="pkg-run">
      <UpdateRunBlock run={run} copy={runCopy} onStop={stop} onClear={clear} />
    </div>
  {/if}
</div>

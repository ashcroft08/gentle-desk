<script lang="ts">
  // The optional D2 CLI card of the General pane (odd/tasks/diagram-tool.md, T4):
  // the probe's state and version, the exact winget command, and the two
  // actions. Reading is a bounded `d2 version`; installing only opens a visible
  // terminal when the user presses Install - never on mount, never silently.
  import { onMount } from 'svelte'
  import { d2CliStatus, openD2Install } from '../bridge'
  import type { D2CliView_Serialize as D2CliView, ToolState } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { d2CliCopy } from './d2-cli-copy'

  const copy = $derived(d2CliCopy(language.current))
  let view = $state<D2CliView | null>(null)
  let checking = $state(false)
  let installing = $state(false)
  let asked = $state(false)
  let installError = $state<string | null>(null)

  const TONE: Record<ToolState, string> = {
    Installed: 'ok',
    Missing: 'quiet',
    Unreadable: 'bad',
  }

  async function refresh(): Promise<void> {
    if (checking) return
    checking = true
    try {
      const answer = await d2CliStatus()
      view = answer ?? { state: 'Unreadable', version: null }
    } finally {
      checking = false
    }
  }

  async function install(): Promise<void> {
    if (installing) return
    installing = true
    installError = null
    try {
      const error = await openD2Install()
      if (error !== null) installError = error
      else asked = true
    } finally {
      installing = false
    }
  }

  onMount(() => {
    void refresh()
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
  <code class="d2cl-cmd">{copy.command}</code>
  <div class="d2cl-acts">
    {#if view !== null && view.state !== 'Installed'}
      <button
        class="btn accent"
        type="button"
        disabled={installing || checking}
        onclick={() => void install()}>{copy.install}</button
      >
    {/if}
    <button class="btn" type="button" disabled={checking} onclick={() => void refresh()}
      >{copy.recheck}</button
    >
  </div>
  {#if view !== null && view.state !== 'Installed'}
    <p class="d2cl-note">{copy.consent}</p>
  {/if}
  {#if asked}
    <p class="d2cl-note" role="status">{copy.afterInstall}</p>
  {/if}
  {#if installError !== null}
    <p class="d2cl-err" role="status">{installError}</p>
  {/if}
</section>

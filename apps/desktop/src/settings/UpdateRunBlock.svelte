<script lang="ts">
  // One in-app update run drawn as a bash tool block (gentle-shell-only T3, S3):
  // the same `.tc-*` shapes as the chat's ToolCard - `$ ` prompt, folded output
  // tail, error lines in the danger colour, running spinner, state and exit code -
  // with the Stop and Clear controls of the Updates pane.
  import type { UpdateRunView_Serialize as UpdateRunView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { foldLines, FOLD_LINES } from '../thread/card'
  import { threadCopy } from '../thread/copy'
  import ToolIcon from '../thread/ToolIcon.svelte'
  import type { UpdatesCopy } from './updates-copy'

  let {
    run,
    copy,
    onStop = () => {},
    onClear = () => {},
  }: {
    run: UpdateRunView
    copy: UpdatesCopy
    onStop?: () => void
    onClear?: () => void
  } = $props()

  const thread = $derived(threadCopy(language.current))
  const failed = $derived(
    !run.running && (run.error !== null || (run.exit_code !== null && run.exit_code !== 0)),
  )
  const stateWord = $derived(
    run.running ? copy.updateRunning : failed ? copy.updateFailed : copy.updateDone,
  )
  const exitLine = $derived(run.exit_code === null ? null : copy.exitCode(run.exit_code))
  let open = $state(false)
  const fold = $derived(foldLines(run.lines, open))
  const hasBody = $derived(run.error !== null || run.lines.length > 0)
</script>

<div class="tool-card update-run" class:run={run.running} class:bad={failed}>
  <div class="tc-head">
    <span class="tc-tool">
      <ToolIcon kind="shell" />
      bash
    </span>
    <span class="tc-chip">bash</span>
    <span class="tc-grow"></span>
    {#if run.truncated}
      <span class="tc-cut">{copy.outputTruncated}</span>
    {/if}
  </div>
  <div class="tc-detail">
    <p class="tc-cmd shell">{run.command}</p>
    {#if hasBody}
      <div class="tc-out">
        {#if run.error !== null}
          <span class="tc-line tc-line-error">{run.error}</span>
        {/if}
        {#each fold.shown as line}
          <span class="tc-line" class:tc-line-error={failed}>{line}</span>
        {/each}
      </div>
      {#if run.lines.length > FOLD_LINES}
        <button class="tc-more" type="button" onclick={() => (open = !open)}>
          {open ? thread.showLess : thread.earlierLines(fold.hidden)}
        </button>
      {/if}
    {/if}
  </div>
  <div class="tc-foot" class:run={run.running} class:bad={failed}>
    {#if run.running}
      <span class="tc-spin" aria-hidden="true"></span>
    {:else if failed}
      <svg class="mark tc-mark" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M6 6l12 12" />
        <path d="M18 6L6 18" />
      </svg>
    {:else}
      <svg class="mark tc-mark" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M4 12l6 6L20 6" />
      </svg>
    {/if}
    <span class="tc-state">
      {stateWord}{#if exitLine !== null}<span class="tc-exit">{` · ${exitLine}`}</span>{/if}
    </span>
    <span class="tc-grow"></span>
    {#if run.running}
      <button class="btn tc-control" type="button" onclick={onStop}>{copy.stopUpdate}</button>
    {:else}
      <button class="btn tc-control" type="button" onclick={onClear}>{copy.clearUpdate}</button>
    {/if}
  </div>
</div>

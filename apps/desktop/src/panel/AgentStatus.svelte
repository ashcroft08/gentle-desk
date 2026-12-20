<script lang="ts">
  // The Agents modal's shared status mark (agents-activity-design T2): a small
  // spinner while running and a quiet dot otherwise, beside the status word.
  // One shape for the table rows and the detail pane; no pill, no extra fill.
  import { statusTone } from './agents-view'

  let { status, label }: { status: string; label: string } = $props()

  const tone = $derived(statusTone(status))
  const running = $derived(status === 'Running' || status === 'running')
</script>

<span class="ag-status {tone}">
  {#if running}
    <span class="ag-st-spin" aria-hidden="true"></span>
  {:else}
    <span class="ag-st-dot" aria-hidden="true"></span>
  {/if}
  <span>{label}</span>
</span>

<style>
  .ag-status {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 500;
    line-height: 1.5;
    white-space: nowrap;
  }

  .ag-status > span:last-child {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ag-status.running { color: var(--accent); }
  .ag-status.done { color: var(--success); }
  .ag-status.failed { color: var(--danger); }
  .ag-status.waiting { color: var(--warning); }

  .ag-st-dot {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: currentColor;
  }

  .ag-st-spin {
    flex: none;
    width: 9px;
    height: 9px;
    border: 1.5px solid currentColor;
    border-top-color: transparent;
    border-radius: 50%;
    animation: ag-st-spin 0.9s linear infinite;
  }

  @keyframes ag-st-spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .ag-st-spin {
      animation: none;
    }
  }
</style>

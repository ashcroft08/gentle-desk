<script lang="ts">
  // The Agents modal's shared status mark (agents-activity-design T2): a tinted
  // pill with a spinner while running and a quiet dot otherwise, used by the
  // table rows, the detail pane and the Activity header.
  import { statusTone } from './agents-view'

  let { status, label }: { status: string; label: string } = $props()

  const tone = $derived(statusTone(status))
  const running = $derived(status === 'Running' || status === 'running')
</script>

<span class="ag-status-pill {tone}">
  {#if running}
    <span class="ag-st-spin" aria-hidden="true"></span>
  {:else}
    <span class="ag-st-dot" aria-hidden="true"></span>
  {/if}
  <span>{label}</span>
</span>

<style>
  .ag-status-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    padding: 2px 9px 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface2);
    color: var(--muted);
    font-size: 11px;
    font-weight: 600;
    line-height: 1.5;
    white-space: nowrap;
  }

  .ag-status-pill > span:last-child {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ag-status-pill.running {
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 35%, var(--border));
    background: color-mix(in srgb, var(--accent) 12%, var(--surface2));
  }

  .ag-status-pill.done {
    color: var(--success);
    border-color: color-mix(in srgb, var(--success) 30%, var(--border));
    background: color-mix(in srgb, var(--success) 10%, var(--surface2));
  }

  .ag-status-pill.failed {
    color: var(--danger);
    border-color: color-mix(in srgb, var(--danger) 35%, var(--border));
    background: color-mix(in srgb, var(--danger) 10%, var(--surface2));
  }

  .ag-status-pill.waiting {
    color: var(--warning);
    border-color: color-mix(in srgb, var(--warning) 35%, var(--border));
    background: color-mix(in srgb, var(--warning) 10%, var(--surface2));
  }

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

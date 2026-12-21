<script lang="ts">
  // The helpers popover over the composer status row (shell-rail-pickers-modal
  // S1): the chat's helpers with their statuses and the button that opens the
  // Agents modal.
  import type {
    HelperRowView_Serialize as HelperRow,
    HelpersView_Serialize as Helpers,
  } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { helperTone } from './chips-view'
  import { chipsCopy } from './chips-copy'

  let {
    helpers,
    tasks,
    onOpenAgents = () => {},
    onOpenActivity = () => {},
  }: {
    helpers: Helpers
    tasks: HelperRow[]
    onOpenAgents?: () => void
    /** Opens that helper's activity in the Agents modal. */
    onOpenActivity?: (id: string) => void
  } = $props()

  const copy = $derived(chipsCopy(language.current))
</script>

<div class="chips-pop" role="dialog" aria-label={copy.helpersTitle}>
  <header class="pop-head">
    <span class="pop-title"><Icon name="users" size={14} /><span>{copy.helpersTitle}</span></span>
    <span class="pop-count">
      <span>{copy.helpersActive(helpers.running)}</span>
      <span>{copy.helpersTotal(tasks.length)}</span>
    </span>
  </header>
  {#if tasks.length === 0}
    <p class="pop-empty">{copy.noHelpers}</p>
  {:else}
    <div class="pop-list">
      {#each tasks as task (task.id)}
        <button type="button" class="helper-card" onclick={() => onOpenActivity(task.id)}>
          <p class="helper-top">
            <span class="dot {helperTone(task.status)}" aria-hidden="true"></span>
            <span class="helper-name">{task.title || task.agent}</span>
            <span class="helper-status {helperTone(task.status)}">{task.status_label}</span>
          </p>
          <p class="helper-meta">{task.agent} · {copy.agentCounts(task.turns, task.tool_calls)}</p>
        </button>
      {/each}
    </div>
  {/if}
  <button type="button" class="pop-btn" onclick={onOpenAgents}>
    <Icon name="users" size={13} /><span>{copy.openAgents}</span>
  </button>
</div>

<style>
  .chips-pop {
    position: absolute;
    right: 0;
    bottom: calc(100% + 10px);
    width: min(330px, calc(100vw - 32px));
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    box-shadow: var(--shadow);
    padding: 10px;
    z-index: 31;
  }

  .pop-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 8px;
  }

  .pop-title {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
  }

  .pop-count {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--muted);
    font-size: 11px;
  }

  .pop-count span {
    padding: 2px 7px;
    border-radius: 999px;
    background: var(--surface2);
    border: 1px solid var(--border);
  }

  .pop-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 260px;
    overflow-y: auto;
  }

  /* A helper card must keep its content height: the list scrolls instead of
     shrinking every card into a strip. */
  .pop-list > :global(*) { flex: none; }

  .helper-card {
    width: 100%;
    padding: 8px 10px;
    border-radius: 10px;
    background: var(--surface2);
    border: 1px solid var(--border);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .helper-card:hover { background: var(--surface2); }

  .helper-top {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    min-width: 0;
  }

  .helper-name {
    flex: 1;
    min-width: 0;
    color: var(--text);
    font-size: 12.5px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .helper-status {
    flex: none;
    font-size: 11px;
    color: var(--muted);
  }

  .helper-status.done,
  .dot.done {
    color: var(--success);
  }

  .helper-status.running,
  .dot.running {
    color: var(--accent);
  }

  .helper-status.failed,
  .dot.failed {
    color: var(--danger);
  }

  .helper-status.waiting,
  .dot.waiting {
    color: var(--warning);
  }

  .dot {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: currentColor;
  }

  .helper-meta {
    margin: 4px 0 0 12px;
    color: var(--muted);
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pop-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    margin-top: 8px;
    padding: 5px 9px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
    color: var(--text);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
  }

  .pop-btn:hover {
    background: var(--surface2);
  }

  .pop-empty {
    margin: 4px 2px 0;
    color: var(--faint);
    font-size: 12px;
  }
</style>

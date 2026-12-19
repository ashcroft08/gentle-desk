<script lang="ts">
  // The sessions of the selected Engram project, each with its own Delete action.
  import type { EngramSessionView_Serialize as EngramSession } from '../contract/bindings'
  import type { EngramCopy } from './copy'

  let {
    copy,
    sessions,
    onDelete,
  }: {
    copy: EngramCopy
    sessions: EngramSession[]
    onDelete: (id: string) => void
  } = $props()
</script>

<section class="engram-sessions" aria-label={copy.sessionsTitle}>
  <h3>{copy.sessionsTitle}</h3>
  {#if sessions.length === 0}
    <p class="engram-empty">{copy.noSessions}</p>
  {:else}
    <ul>
      {#each sessions as session (session.id)}
        <li>
          <span class="sid mono" title={session.id}>{session.id}</span>
          <span class="meta">{copy.sessionMeta(session.started_at, session.observation_count)}</span>
          {#if session.summary}<span class="summary">{session.summary}</span>{/if}
          <button
            class="btn engram-danger"
            type="button"
            aria-label={copy.deleteSessionNamed(session.id)}
            onclick={() => onDelete(session.id)}
          >
            {copy.delete}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .engram-sessions {
    border-top: 1px solid var(--border);
    padding: 10px 16px 12px;
    max-height: 190px;
    overflow: auto;
  }
  h3 {
    margin: 0 0 6px;
    font-size: 12px;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 4px 10px;
    padding: 5px 0;
  }
  li + li {
    border-top: 1px dashed var(--border);
  }
  .sid {
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    font-size: 11.5px;
    color: var(--muted);
    white-space: nowrap;
  }
  .summary {
    grid-column: 1 / -1;
    font-size: 12px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .engram-danger {
    color: var(--danger);
  }
  .engram-empty {
    margin: 4px 0 0;
    font-size: 12.5px;
    color: var(--muted);
  }
</style>

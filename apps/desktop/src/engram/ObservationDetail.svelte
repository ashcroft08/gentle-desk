<script lang="ts">
  // The Engram memory detail: metadata chips and the body rendered through the
  // thread's sanitized Markdown pipeline, either as What/Why/Where/Learned
  // sections or as one freeform document.
  import type { EngramObservationView_Serialize as EngramObservation } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import Markdown from '../thread/Markdown.svelte'
  import { createMarkdownCache } from '../thread/markdown'
  import type { EngramCopy } from './copy'

  let {
    copy,
    observation,
    onDelete,
  }: {
    copy: EngramCopy
    observation: EngramObservation | null
    onDelete: (observation: EngramObservation) => void
  } = $props()

  const markdown = createMarkdownCache()
  const stamp = $derived(
    observation === null ? '' : `${observation.id ?? ''}-${observation.updated_at}`,
  )
</script>

<section class="engram-detail" aria-label={observation?.title ?? copy.memories}>
  {#if observation === null}
    <p class="engram-empty">{copy.selectObservation}</p>
  {:else}
    <header>
      <div class="head">
        <h3>{observation.title}</h3>
        <button
          class="ic danger"
          type="button"
          aria-label={copy.deleteObservationNamed(observation.title)}
          title={copy.deleteObservationNamed(observation.title)}
          onclick={() => observation && onDelete(observation)}
        >
          <Icon name="trash" size={16} />
        </button>
      </div>
      <div class="meta">
        <span class="chip">#{observation.id ?? ''}</span>
        <span class="chip">{observation.kind}</span>
        {#if observation.scope}<span class="chip">{observation.scope}</span>{/if}
        {#if observation.topic_key}<span class="chip mono">{observation.topic_key}</span>{/if}
        {#if observation.project}<span class="chip">{observation.project}</span>{/if}
        <span class="chip">{copy.revisions(observation.revision_count)}</span>
      </div>
      <p class="date">{observation.updated_at}</p>
    </header>
    <div class="body">
      {#if observation.sections !== null && observation.sections.length > 0}
        {#each observation.sections as section, index (`${stamp}-${index}`)}
          <section class="section">
            <h4>{copy.sectionLabel(section.kind)}</h4>
            <Markdown html={markdown.htmlFor(`engram-${stamp}-${index}`, section.body)} />
          </section>
        {/each}
      {:else}
        <Markdown html={markdown.htmlFor(`engram-${stamp}`, observation.content)} />
      {/if}
    </div>
  {/if}
</section>

<style>
  .engram-detail {
    min-height: 0;
    overflow: auto;
    padding: 12px 18px 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  header .head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  header h3 {
    margin: 0 0 6px;
    font-size: 15px;
    overflow-wrap: anywhere;
  }
  .head :global(.ic) {
    flex: none;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .chip {
    font-size: 11px;
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 0 6px;
    color: var(--muted);
  }
  .mono {
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
  }
  .date {
    margin: 4px 0 0;
    font-size: 12.5px;
    color: var(--muted);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .section h4 {
    margin: 0 0 4px;
    font-size: 12px;
    color: var(--accent);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .engram-empty {
    margin: 6px 0;
    font-size: 12.5px;
    color: var(--muted);
  }
</style>

<script lang="ts">
  // The new-chat sheet's model and effort pickers (pwa-parity S6): a brand-new
  // chat has no child yet, so the choices come from the app's own composer
  // catalog (`GET api/composer`, the foreground chip's lists). Both start on
  // "As on the computer" - the defaults the chat would use anyway - and the
  // sheet sends only what was actually picked. A run whose catalog is empty or
  // unarmed draws no picker at all.
  import { onMount } from 'svelte'
  import type { LanguageView } from '../../../src/phone/contract'
  import { COMPOSER_URL } from '../api'
  import { catalogOf, modelKey, type Catalog, type CatalogModel } from '../composer/catalog'
  import { tuneCopy } from '../composer/tuneCopy'
  import { get, type Read } from '../read'

  let {
    language,
    read = get,
    model = $bindable(null),
    effort = $bindable(null),
  }: {
    language: LanguageView
    read?: Read<unknown>
    model?: CatalogModel | null
    effort?: string | null
  } = $props()

  const copy = $derived(tuneCopy(language))
  let catalog = $state<Catalog | null>(null)

  onMount(async () => {
    const answer = await read(COMPOSER_URL)
    catalog = answer.ok ? catalogOf(answer.data) : null
  })

  function pickModel(value: string): void {
    if (value === '' || catalog === null) {
      model = null
      return
    }
    model = catalog.models.find((choice) => modelKey(choice) === value) ?? null
  }

  function pickEffort(value: string): void {
    effort = value === '' ? null : value
  }
</script>

{#if catalog !== null && (catalog.models.length > 0 || catalog.thinking_levels.length > 0)}
  <div class="pwa-tune-pick">
    {#if catalog.models.length > 0}
      <label class="pwa-lbl" for="pwa-new-model">{copy.model}</label>
      <select
        id="pwa-new-model"
        class="pwa-select"
        aria-label={copy.model}
        value={model === null ? '' : modelKey(model)}
        onchange={(ev) => pickModel((ev.currentTarget as HTMLSelectElement).value)}
      >
        <option value="">{copy.computerDefault}</option>
        {#each catalog.models as choice (modelKey(choice))}
          <option value={modelKey(choice)}>{choice.name}</option>
        {/each}
      </select>
    {/if}
    {#if catalog.thinking_levels.length > 0}
      <label class="pwa-lbl" for="pwa-new-effort">{copy.effort}</label>
      <select
        id="pwa-new-effort"
        class="pwa-select"
        aria-label={copy.effort}
        value={effort ?? ''}
        onchange={(ev) => pickEffort((ev.currentTarget as HTMLSelectElement).value)}
      >
        <option value="">{copy.computerDefault}</option>
        {#each catalog.thinking_levels as level (level)}
          <option value={level}>{level}</option>
        {/each}
      </select>
    {/if}
  </div>
{/if}

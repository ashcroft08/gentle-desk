<script lang="ts">
  // The conversation screen's Panel tab (pwa-parity S9): the chat's own Cambios,
  // Trabajos and Revisión from the same chat detail snapshot the desktop panel
  // draws from. The three sections keep their own words and controls.
  import type { LanguageView, PhoneChatDetailView_Serialize as Detail } from '../../../src/phone/contract'
  import { perform, type Act } from '../act'
  import Changes from '../panel/Changes.svelte'
  import Jobs from '../panel/Jobs.svelte'
  import Review from '../panel/Review.svelte'
  import { panelWords } from '../panel/copy'

  let {
    detail,
    language,
    now = 0,
    act = perform,
  }: { detail: Detail; language: LanguageView; now?: number; act?: Act } = $props()

  const words = $derived(panelWords(language))
</script>

<div class="pwa-list pwa-panel">
  <section class="pwa-panel-sec" aria-labelledby="pwa-panel-changes">
    <h2 class="pwa-panel-h" id="pwa-panel-changes">{words.sections.changes}</h2>
    <Changes changes={detail.changes ?? null} copy={words} />
  </section>
  <section class="pwa-panel-sec" aria-labelledby="pwa-panel-jobs">
    <h2 class="pwa-panel-h" id="pwa-panel-jobs">{words.sections.jobs}</h2>
    <Jobs jobs={detail.jobs ?? null} {language} {now} copy={words} />
  </section>
  <section class="pwa-panel-sec" aria-labelledby="pwa-panel-review">
    <h2 class="pwa-panel-h" id="pwa-panel-review">{words.sections.review}</h2>
    <Review chat={detail.chat.id} review={detail.review ?? null} {act} copy={words} />
  </section>
</div>

<script lang="ts">
  // The chat's loading screen (phone-chat-states T3/S6, artboard
  // chat_cargando.html): while the first snapshot has not arrived, the body is
  // busy and says so in one quiet status row, a pulsing skeleton holds the space
  // of two user bubbles and two assistant replies, and the composer stays drawn
  // in its disabled state instead of disappearing.
  import type { LanguageView } from '../../../src/phone/contract'
  import type { PhoneCopy } from '../copy'
  import Dock from '../composer/Dock.svelte'

  let { language, copy }: { language: LanguageView; copy: PhoneCopy } = $props()

  const TURNS = [
    { bubble: '192px', lines: ['100%', '92%', '75%'] },
    { bubble: '240px', lines: ['100%', '83%', '67%'] },
  ] as const
</script>

<main class="pwa-load" aria-busy="true">
  <p class="pwa-load-status" role="status">
    <span class="pwa-spin" aria-hidden="true"></span>
    <span>{copy.loadingChat}</span>
  </p>
  <div class="pwa-load-sk" aria-hidden="true">
    {#each TURNS as turn, index (index)}
      <div class="pwa-sk-u">
        <span class="pwa-sk pwa-skb" style="width: {turn.bubble}"></span>
      </div>
      <div class="pwa-sk-a">
        {#each turn.lines as width, line (line)}
          <span class="pwa-sk pwa-skl" style="width: {width}"></span>
        {/each}
      </div>
    {/each}
  </div>
</main>

<Dock chat="" working={false} {language} disabled placeholder={copy.loadingChatPlaceholder} />

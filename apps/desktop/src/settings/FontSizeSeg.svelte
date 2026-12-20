<script lang="ts">
  // The size control (S2): the house's segmented control, one step taller - the
  // cells carry their own "Aa" at that step's pixels, so the size is read as well
  // as named (a style extension of `.seg`, S5). Four closed steps over the 14px
  // base: no free number and no 150%.
  //
  // The cells are radios of one group and every step is a tab stop, the way the
  // house's other segmented controls behave; the choice leaves through `onpick`,
  // and the block adds the current family to it.
  import { language } from '../i18n/language.svelte'
  import { FONT_SIZES, FONT_SIZE_PX } from '../theme/font'
  import type { FontSizeView } from '../contract/bindings'
  import { fontCopy } from './font-copy'

  let { size, onpick }: { size: FontSizeView; onpick: (size: FontSizeView) => void } = $props()

  /** The block's words, in the language the app holds (S6). */
  const copy = $derived(fontCopy(language.current))
</script>

<div class="fnt-seg" role="radiogroup" aria-label={copy.sizeGroup} id="settings-control-font-size" tabindex="-1">
  {#each FONT_SIZES as step (step)}
    <button
      type="button"
      role="radio"
      aria-checked={step === size}
      onclick={() => onpick(step)}
    >
      <!-- Decoration: the step's own word is its label. -->
      <span class="fnt-step-aa" style:font-size={FONT_SIZE_PX[step]} aria-hidden="true">Aa</span>
      <span class="fnt-step">{copy.steps[step]}</span>
    </button>
  {/each}
</div>

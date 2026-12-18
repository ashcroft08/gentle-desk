<script lang="ts">
  // The Appearance section's typography, under the theme cards: the family picker
  // (S1), the size control (S2) and the live preview (S3), in the order and the
  // shapes the approved artboard draws (design/appearance-typography/
  // 01-typography.html).
  //
  // The two choices are ONE intent (S4): `SetFont { font, font_size }` carries the
  // pair the live push is drawing, whichever control moved, so a family can never
  // arrive without the size it was chosen at. The props come from that push, like
  // the theme cards' theme, and never from the dialog's one read.
  //
  // The preview is the promise SHOWN: one sentence in the current family and size
  // (the very pair the paint applies to the whole window), beside a path and a
  // command that stay monospace at their own size and take nothing from the choice.
  import { dispatchIntent } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import { FONT_SIZE_PX, FONT_STACKS } from '../theme/font'
  import type { FontSizeView, FontView } from '../contract/bindings'
  import FontPicker from './FontPicker.svelte'
  import FontSizeSeg from './FontSizeSeg.svelte'
  import { fontCopy } from './font-copy'

  let { font, font_size: size }: { font: FontView; font_size: FontSizeView } = $props()

  /** The block's words, in the language the app holds (S6). */
  const copy = $derived(fontCopy(language.current))

  /**
   * One choice, one intent, and BOTH values: the field that did not move travels
   * as the push is drawing it, so the pair is applied together and a choice
   * already chosen sends nothing.
   */
  function set(next: { font?: FontView; font_size?: FontSizeView }): void {
    const chosen = { font: next.font ?? font, font_size: next.font_size ?? size }
    if (chosen.font === font && chosen.font_size === size) return
    void dispatchIntent({ type: 'SetFont', data: chosen })
  }
</script>

<div class="fnt-row">
  <div class="fnt-field">
    <p class="pane-label">{copy.familyGroup}</p>
    <FontPicker {font} onpick={(next) => set({ font: next })} />
  </div>

  <div class="fnt-field">
    <p class="pane-label">{copy.sizeGroup}</p>
    <FontSizeSeg {size} onpick={(next) => set({ font_size: next })} />
  </div>
</div>

<div class="fnt-field">
  <p class="pane-label">{copy.previewGroup}</p>
  <div class="fnt-pv">
    <!-- The sentence wears the choice in place, so it reads even before the next
         push repaints the window behind the dialog. -->
    <p
      class="fnt-pv-p"
      style:font-family={FONT_STACKS[font]}
      style:font-size={FONT_SIZE_PX[size]}
    >{copy.previewSentence}</p>
    <div class="fnt-pv-sep"></div>
    <!-- The monospace promise, drawn: its own stack and its own size, never the
         choice's (the sizes are the stylesheet's explicit pixels, so they stay). -->
    <p class="fnt-pv-mono">
      <span class="fnt-pv-prompt">❯</span> cd ~/dev/gentle-desk/crates/runtime/src/app_config
    </p>
  </div>
</div>

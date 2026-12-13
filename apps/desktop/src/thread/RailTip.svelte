<script lang="ts">
  // The rail's one bubble (thread-navigation T3, S4): the first line of the
  // message whose tick is hovered or focused, opened to the LEFT of the lane.
  //
  // It is the ticks' accessible DESCRIPTION, so it is not hidden from a screen
  // reader - `aria-describedby` names it - and it is never a click target. Its
  // width is its TEXT's (`width: max-content`, capped): an absolutely positioned
  // box with only a `max-width` shrinks to the lane's 18 px and breaks the line
  // word by word, the defect ProfileTip was fixed for. Anchoring it to the tick's
  // left edge is what keeps it inside the window: the lane already touches the
  // window's right edge, so the bubble can only grow towards the text.
  //
  // Its face is the HOUSE's tooltip, token for token the profile tab's
  // (ProfileTip): the dark surface, a border, the text colour, the house's shadow,
  // radius 8 and 12 px. It used to be an inverted light bubble with dark text,
  // which read as a piece of another app in the maintainer's window.
  let {
    tipId,
    tip,
  }: {
    /** The id every tick describes itself with. */
    tipId: string
    /** The bubble's words and place, or `null` while nothing is hovered. */
    tip: { text: string; top: number } | null
  } = $props()
</script>

<span class="rail-tip" class:on={tip !== null} id={tipId} role="tooltip" style:top="{tip?.top ?? 0}px">
  {tip?.text ?? ''}</span
>

<style>
  .rail-tip {
    position: absolute;
    right: calc(100% + 10px);
    transform: translateY(-50%);
    width: max-content;
    max-width: 280px;
    padding: 7px 9px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
    box-shadow: var(--shadow);
    color: var(--text);
    font-size: 12px;
    line-height: 1.45;
    white-space: normal;
    pointer-events: none;
    z-index: 20;
    opacity: 0;
  }

  .rail-tip.on {
    opacity: 1;
  }
</style>

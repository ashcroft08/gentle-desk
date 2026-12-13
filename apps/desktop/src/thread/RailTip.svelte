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
    background: var(--text);
    color: var(--bg);
    font-size: 12px;
    line-height: 1.35;
    padding: 6px 8px;
    border-radius: 6px;
    opacity: 0;
    pointer-events: none;
    z-index: 20;
  }

  .rail-tip.on {
    opacity: 1;
  }
</style>

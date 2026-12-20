<script lang="ts">
  // The effort picker's popover body (shell-rail-pickers-modal S1): the level
  // caption, title and description, the level slider and the chat-thinking
  // hide/show toggle.
  import Icon from '../icons/Icon.svelte'
  import { thinkingVisible } from '../thread/thinking.svelte'
  import type { ComposerCopy } from './copy'
  import EffortSlider from './EffortSlider.svelte'

  let {
    level,
    levels,
    index,
    label,
    labelOf,
    copy,
    onPick,
  }: {
    level: string
    levels: string[]
    index: number
    label: string
    labelOf: string
    copy: ComposerCopy
    onPick: (index: number) => void
  } = $props()
</script>

<header class="eff-head">
  <span class="eff-cap"><Icon name="effort" size={13} /><span>{copy.effortCaption}</span></span>
  <span class="eff-now">{labelOf}</span>
</header>
<div class="eff-body">
  <h3 class="eff-title">{copy.effortTitle(level)}</h3>
  <p class="eff-why">{copy.effortWhy(level)}</p>
  <EffortSlider {levels} {index} {level} {label} {labelOf} {copy} {onPick} />
</div>
<footer class="eff-foot">
  <div class="eff-think">
    <p class="eff-think-t">{copy.thinkingInChat}</p>
    <p class="eff-think-w">{copy.thinkingInChatWhy}</p>
  </div>
  <div class="eff-toggle" role="group" aria-label={copy.thinkingInChat}>
    <button
      type="button"
      class:on={!thinkingVisible.current}
      aria-pressed={!thinkingVisible.current}
      onclick={() => thinkingVisible.set(false)}
    >
      {copy.thinkingHide}
    </button>
    <button
      type="button"
      class:on={thinkingVisible.current}
      aria-pressed={thinkingVisible.current}
      onclick={() => thinkingVisible.set(true)}
    >
      {copy.thinkingShow}
    </button>
  </div>
</footer>

<style>
  .eff-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    color: var(--faint);
    font-size: 11px;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .eff-cap {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .eff-now {
    color: var(--muted);
    font-size: 11px;
    letter-spacing: 0;
    text-transform: none;
  }

  .eff-body {
    margin-top: 6px;
  }

  .eff-title {
    margin: 0;
    font-size: 13.5px;
    font-weight: 600;
    color: var(--accent);
  }

  .eff-why {
    margin: 3px 0 0;
    color: var(--muted);
    font-size: 11.5px;
    line-height: 1.4;
  }

  .eff-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: 10px;
    padding-top: 10px;
    border-top: 1px solid var(--border);
    text-align: left;
  }

  .eff-think-t {
    margin: 0;
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
  }

  .eff-think-w {
    margin: 2px 0 0;
    color: var(--muted);
    font-size: 11px;
    line-height: 1.35;
  }

  .eff-toggle {
    flex: none;
    display: inline-flex;
    padding: 2px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
  }

  .eff-toggle button {
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 4px 9px;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
  }

  .eff-toggle button.on {
    background: var(--surface);
    border-color: var(--border);
    color: var(--text);
    font-weight: 600;
  }

  .eff-toggle button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
</style>

<script lang="ts">
  // The effort picker's level slider (shell-rail-pickers-modal S1): the track,
  // its stops, the knob and the labels under it.
  import Icon from '../icons/Icon.svelte'
  import type { ComposerCopy } from './copy'

  let {
    levels,
    index,
    level,
    label,
    labelOf,
    copy,
    onPick,
  }: {
    levels: string[]
    index: number
    level: string
    label: string
    labelOf: string
    copy: ComposerCopy
    onPick: (index: number) => void
  } = $props()
</script>

<div class="eff-slider">
  <div class="eff-track" aria-hidden="true">
    {#if levels.length > 1}
      <span class="eff-fill" style="width: {(index / (levels.length - 1)) * 100}%"></span>
    {/if}
    {#each levels as stop, stopIndex (stop)}
      <span
        class="eff-stop"
        class:on={stopIndex === index}
        style="left: {levels.length > 1 ? (stopIndex / (levels.length - 1)) * 100 : 0}%"
      ></span>
    {/each}
    <span
      class="eff-knob"
      style="left: {levels.length > 1 ? (index / (levels.length - 1)) * 100 : 0}%"
    >
      <Icon name="effort" size={12} />
    </span>
  </div>
  <input
    class="eff-range"
    type="range"
    min="0"
    max={Math.max(0, levels.length - 1)}
    step="1"
    value={index}
    aria-label={label}
    aria-valuetext={labelOf}
    oninput={(event) => onPick(Number((event.currentTarget as HTMLInputElement).value))}
  />
  <div class="eff-labels" aria-hidden="true">
    {#each levels as stop (stop)}
      <span class:on={stop === level}>{copy.effortLevel(stop)}</span>
    {/each}
  </div>
</div>

<style>
  .eff-slider {
    position: relative;
    margin: 12px 4px 0;
    padding-bottom: 17px;
  }

  .eff-track {
    position: relative;
    height: 24px;
    border-radius: 999px;
    background: var(--surface2);
    border: 1px solid var(--border);
  }

  .eff-fill {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    border-radius: 999px;
    background: var(--tint);
  }

  .eff-stop {
    position: absolute;
    top: 50%;
    width: 2px;
    height: 2px;
    border-radius: 999px;
    background: var(--faint);
    transform: translate(-50%, -50%);
    z-index: 1;
  }

  .eff-stop.on {
    opacity: 0;
  }

  .eff-knob {
    position: absolute;
    top: 50%;
    display: inline-grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 999px;
    background: var(--surface);
    color: var(--accent);
    border: 1px solid var(--border);
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.35);
    transform: translate(-50%, -50%);
    z-index: 2;
    pointer-events: none;
  }

  .eff-range {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 24px;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  .eff-range:focus-visible + .eff-labels {
    outline: 2px solid var(--accent);
    outline-offset: 4px;
    border-radius: 4px;
  }

  .eff-labels {
    display: flex;
    justify-content: space-between;
    margin-top: 6px;
    color: var(--faint);
    font-size: 10.5px;
  }

  .eff-labels .on {
    color: var(--accent);
    font-weight: 600;
  }
</style>

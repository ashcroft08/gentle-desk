<script lang="ts">
  // One panel's resize handle (panel-resize): a vertical separator on the
  // panel's inner edge. Drag previews live and commits once on release; arrow
  // keys step 16px, Home/End jump to the range's ends and a double-click resets
  // the panel to its default width. The `kind` class positions it on its edge.
  import { PANEL_RANGES, dragPanelWidth, type PanelKey } from './panels'
  import { commitWidths, edgeWidth, nudgeWidth, panelWidths, previewWidth, resetWidth } from './widths.svelte'

  let { kind, label }: { kind: PanelKey; label: string } = $props()

  const range = $derived(PANEL_RANGES[kind])
  const value = $derived(panelWidths[kind])
  let drag = $state<{ id: number; startX: number; startWidth: number } | null>(null)

  function down(event: PointerEvent): void {
    if (event.button !== 0) return
    drag = { id: event.pointerId, startX: event.clientX, startWidth: value }
    ;(event.currentTarget as HTMLElement | null)?.setPointerCapture?.(event.pointerId)
    event.preventDefault()
  }

  function move(event: PointerEvent): void {
    if (drag === null || event.pointerId !== drag.id) return
    previewWidth(kind, dragPanelWidth(kind, drag.startWidth, event.clientX - drag.startX))
  }

  function up(event: PointerEvent): void {
    if (drag === null || event.pointerId !== drag.id) return
    ;(event.currentTarget as HTMLElement | null)?.releasePointerCapture?.(event.pointerId)
    drag = null
    commitWidths()
  }

  function key(event: KeyboardEvent): void {
    if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
      event.preventDefault()
      nudgeWidth(kind, event.key === 'ArrowRight' ? 1 : -1)
      return
    }
    if (event.key === 'Home') {
      event.preventDefault()
      edgeWidth(kind, 'min')
      return
    }
    if (event.key === 'End') {
      event.preventDefault()
      edgeWidth(kind, 'max')
    }
  }

  function reset(): void {
    resetWidth(kind)
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class="resizer {kind}"
  class:dragging={drag !== null}
  role="separator"
  aria-orientation="vertical"
  aria-label={label}
  aria-valuenow={value}
  aria-valuemin={range.min}
  aria-valuemax={range.max}
  tabindex="0"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  onkeydown={key}
  ondblclick={reset}
></div>

<style>
  .resizer { position: absolute; top: 0; bottom: 0; width: 8px; z-index: 25; cursor: col-resize; touch-action: none; }
  .resizer::after { content: ''; position: absolute; top: 0; bottom: 0; left: 3px; width: 2px; background: transparent; transition: background 120ms ease; }
  .resizer:hover::after, .resizer.dragging::after, .resizer:focus-visible::after { background: var(--accent); }
  .resizer:focus-visible { outline: none; }
  .resizer.sidebar { left: calc(var(--sidebar-w, 280px) - 4px); }
  .resizer.status, .resizer.terminal { right: calc(clamp(280px, var(--status-w, 320px), var(--status-max, min(420px, 42vw))) + var(--rail-w, 44px) - 4px); }
  .resizer.thread { right: auto; left: -4px; }
</style>

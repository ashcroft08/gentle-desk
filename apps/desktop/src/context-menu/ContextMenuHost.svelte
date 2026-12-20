<script lang="ts">
  // A small app-styled context menu over the webview's native one (which shows
  // Inspect, Print and browser-only entries). Text selection offers Copy; an
  // editable field offers Cut/Copy/Paste/Select all. No native browser menu.
  import { language } from '../i18n/language.svelte'
  import { contextMenuCopy, type MenuActionId } from './copy'
  import {
    copyLink,
    copySelection,
    cutSelection,
    isReadOnly,
    menuActionIds,
    menuAt,
    pasteInto,
    selectAllIn,
    shortcutFor,
    type MenuState,
  } from './actions'

  const copy = $derived(contextMenuCopy(language.current))
  const mac = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform)
  let menu = $state<MenuState | null>(null)
  let active = $state(0)
  let panel = $state<HTMLElement | null>(null)
  const readOnly = $derived(menu?.editable ? isReadOnly(menu.editable) : false)
  const ids = $derived(menu === null ? [] : menuActionIds(menu, readOnly))

  function close(): void {
    menu = null
    active = 0
  }

  function open(event: MouseEvent): void {
    if (event.target instanceof Node && panel?.contains(event.target)) {
      event.preventDefault()
      return
    }
    event.preventDefault()
    const next = menuAt(event)
    if (next === null) {
      close()
      return
    }
    const count = menuActionIds(next, next.editable ? isReadOnly(next.editable) : false).length
    const width = 208
    const height = count * 32 + 10
    const maxX = Math.max(8, window.innerWidth - width - 8)
    const maxY = Math.max(8, window.innerHeight - height - 8)
    menu = {
      ...next,
      x: Math.min(Math.max(8, next.x), maxX),
      y: Math.min(Math.max(8, next.y), maxY),
    }
    active = 0
  }

  async function run(id: MenuActionId): Promise<void> {
    const current = menu
    if (current === null) return
    close()
    if (id === 'copy') await copySelection(current)
    else if (id === 'cut') await cutSelection(current)
    else if (id === 'paste') await pasteInto(current)
    else if (id === 'selectAll') selectAllIn(current)
    else if (id === 'copyLink') await copyLink(current)
  }

  function keyed(event: KeyboardEvent): void {
    if (menu === null) return
    if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      close()
      return
    }
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      active = (active + 1) % Math.max(ids.length, 1)
      return
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault()
      active = (active - 1 + ids.length) % Math.max(ids.length, 1)
      return
    }
    if (event.key === 'Enter') {
      event.preventDefault()
      const id = ids[active]
      if (id !== undefined) void run(id)
    }
  }

  $effect(() => {
    const onContext = (event: MouseEvent) => open(event)
    const onDown = (event: MouseEvent) => {
      if (menu !== null && !(event.target instanceof Node && panel?.contains(event.target))) close()
    }
    const onKey = (event: KeyboardEvent) => keyed(event)
    const dismiss = () => close()
    window.addEventListener('contextmenu', onContext)
    window.addEventListener('mousedown', onDown, true)
    window.addEventListener('keydown', onKey)
    window.addEventListener('resize', dismiss)
    window.addEventListener('blur', dismiss)
    window.addEventListener('scroll', dismiss, true)
    return () => {
      window.removeEventListener('contextmenu', onContext)
      window.removeEventListener('mousedown', onDown, true)
      window.removeEventListener('keydown', onKey)
      window.removeEventListener('resize', dismiss)
      window.removeEventListener('blur', dismiss)
      window.removeEventListener('scroll', dismiss, true)
    }
  })
</script>

{#if menu !== null && ids.length > 0}
  <div
    class="ctx-menu"
    role="menu"
    tabindex="-1"
    bind:this={panel}
    style="left: {menu.x}px; top: {menu.y}px"
    oncontextmenu={(event) => event.preventDefault()}
  >
    {#each ids as id, index (id)}
      <button
        class="ctx-item"
        class:active={index === active}
        type="button"
        role="menuitem"
        onmouseenter={() => (active = index)}
        onclick={() => void run(id)}
      >
        <span class="ctx-label">{copy[id]}</span>
        {#if shortcutFor(id, mac) !== ''}
          <span class="ctx-key" aria-hidden="true">{shortcutFor(id, mac)}</span>
        {/if}
      </button>
    {/each}
  </div>
{/if}

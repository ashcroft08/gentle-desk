<script lang="ts">
  import { tick, untrack } from 'svelte'
  import Icon from '../icons/Icon.svelte'
  import { opensAbove, passesEdge, scrollBand, scrollRight } from './edges'
  import { activeAt, choiceLabel, filterChoices, labelOf, moveActive } from './route-filter'
  // ONE cell of an agent row (profiles-editor T4, artboard 06 state 3): the value
  // is a BUTTON, and the button opens a picker of the choices that cell may hold -
  // the app's own model catalog for a model, the seven efforts for a thinking
  // level. The cell writes nothing itself: it answers `onPick` with the choice the
  // user made and `onClear` when the user empties it, and the row's draft is what
  // decides when anything is saved.
  //
  // The same component draws both cells, so the two pickers cannot drift apart:
  // what differs between them is only the choice list, its label and the word for
  // an empty cell, and all three are props.
  //
  // The MODEL picker is the long one, so it alone can be FILTERED (the maintainer's
  // ruling, profile-management L11 a): with `filterable` the picker opens with the
  // caret in a search field, typing narrows on the name the cell draws, on the id
  // it stores and on the provider hint, arrows move one highlighted row through
  // the FILTERED list, Enter picks it, and Escape still closes. The thinking picker
  // keeps its seven levels and draws no field at all.
  //
  // The two MODEL cells draw what the chat's own picker draws (the maintainer's
  // request): the catalog's display NAME, with the provider beside it, never the
  // raw `provider/model_id` the cell stores. An id the catalog does not hold - a
  // provider whose auth did not resolve - is drawn as the id itself, and the id
  // stays one hover away on every filled cell, so it is never lost to a name.
  //
  // The panel's class is its own (`route-pop`), never `.popover`: app.css has a GLOBAL
  // `.popover` (the composer's picker) whose `bottom` and `right` also applied here, and
  // with `top` and `bottom` both set the panel collapsed to a bar with no options (the
  // maintainer's real window, 2026-12-12). The search field's class is its own for the
  // same reason (`route-search`, not the global `.filter`).
  let {
    label,
    value,
    none,
    choices,
    empty,
    clearLabel,
    filterable = false,
    searchPlaceholder = '',
    noMatch = '',
    disabled = false,
    onPick,
    onClear,
  }: {
    /** The cell's own name, for the button and for the picker it opens. */
    label: string
    /** What the cell holds right now; `''` is no value at all. */
    value: string
    /** The word drawn for a cell that holds no value. */
    none: string
    /** The choices, in the order the catalog reports them. */
    choices: { value: string; label?: string; hint?: string }[]
    /** One line for a cell that has nothing to offer (a catalog that is empty). */
    empty: string
    /** The action that empties the cell, beside the choices. */
    clearLabel: string
    /** Whether the picker offers a search field (the model catalog is long). */
    filterable?: boolean
    /** The search field's word, drawn as its name and as its placeholder. */
    searchPlaceholder?: string
    /** One quiet line for a search that matched nothing. */
    noMatch?: string
    /** A save is in flight for this chat: the cell opens nothing. */
    disabled?: boolean
    /** The user chose `value`. */
    onPick: (value: string) => void
    /** The user emptied the cell. */
    onClear: () => void
  } = $props()

  /** Whether the picker is open. Closed until the cell is clicked. */
  let open = $state(false)

  /** The typed search, and the row the arrows moved to inside the filtered list. */
  let filter = $state('')
  let active = $state(0)

  /** The search field itself: bound only on a filterable picker. */
  let box: HTMLInputElement | null = $state(null)

  /** The choices the typed search keeps, and the row highlighted among them. */
  const visible = $derived(filterChoices(choices, filter))
  const activeIndex = $derived(activeAt(visible, active))

  /** What the closed cell draws: the catalog's name, else the id it stores. */
  // A catalog NAME is drawn in the app's own font, as the chat's picker draws it; a raw
  // id (a level, or a model the catalog lacks) keeps the monospace that ids wear.
  const shown = $derived(labelOf(choices, value))

  /**
   * The id the cell points at with `aria-controls`. One counter per instance:
   * a page may draw a whole table of these, and two cells may never claim the
   * same id.
   */
  const panel = `agent-picker-${next++}`

  /** The cell the picker belongs to, for the key that closes it from anywhere. */
  let field: HTMLButtonElement | null = $state(null)

  /** The cell's box and the open panel, measured together as the panel opens. */
  let cell: HTMLElement | null = $state(null)
  let panelEl: HTMLElement | null = $state(null)

  /**
   * Whether the panel hangs from the cell's RIGHT edge. The panel is
   * `min-width: 260px` and opens under the cell, so in the table's last column it
   * reached past the card and the profile's own scroller grew a horizontal bar
   * while it was open (the maintainer's report). The edge it must respect is the
   * COLUMN's - with the status panel open, 320 px narrower than the window.
   */
  let end = $state(false)

  /**
   * Whether the panel hangs above the cell: on the last rows the panel under the
   * cell dropped past the profile's scroller and grew its vertical scroll, so it
   * flips above when the column has more room there.
   */
  let up = $state(false)

  /** Opens or closes the picker; an open one is measured against the column. */
  async function toggle(): Promise<void> {
    open = disabled ? false : !open
    if (!open) return
    await tick()
    const box = cell
    const panel = panelEl
    if (box === null || panel === null) return
    const cellRect = box.getBoundingClientRect()
    const panelRect = panel.getBoundingClientRect()
    end = passesEdge(cellRect.left, panelRect.width, scrollRight(box))
    up = opensAbove(cellRect.top, cellRect.bottom, panelRect.height, scrollBand(box))
  }

  // Opening resets the search and highlights the stored choice, so a second open
  // never inherits the last one. Only `open` may re-run this: the catalog arrives
  // as a new array on every push, so reading it tracked here would wipe the field
  // while the user types (the composer's pill learned this the hard way).
  $effect(() => {
    if (!open) return
    untrack(() => {
      filter = ''
      const stored = choices.findIndex((choice) => choice.value === value)
      active = stored < 0 ? 0 : stored
    })
  })

  // The caret lands in the search field as the picker opens, and nowhere else:
  // a picker without one leaves the focus where the user put it.
  $effect(() => {
    if (open) box?.focus()
  })

  /** Escape is the popover's own dismissal, wherever the focus is. */
  $effect(() => {
    if (!open) return
    const close = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return
      open = false
      field?.focus()
    }
    window.addEventListener('keydown', close)
    return () => window.removeEventListener('keydown', close)
  })

  /**
   * The search field's own keys: an arrow moves the highlighted row one step
   * (clamping at both ends of the filtered list), Enter picks that row, and a
   * search that matched nothing makes Enter do nothing at all.
   */
  function keyed(event: KeyboardEvent): void {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      active = moveActive(visible, activeIndex, event.key === 'ArrowDown' ? 1 : -1)
      return
    }
    if (event.key !== 'Enter') return
    event.preventDefault()
    const choice = visible[activeIndex]
    if (choice !== undefined) choose(choice.value)
  }

  function choose(choice: string): void {
    open = false
    onPick(choice)
  }

  function clear(): void {
    open = false
    onClear()
  }
</script>

<script lang="ts" module>
  /** One id per cell drawn, so `aria-controls` names a picker no other one claims. */
  let next = 0
</script>

<div class="cell" bind:this={cell}>
  <button
    bind:this={field}
    class="field"
    type="button"
    aria-label={label}
    aria-expanded={open}
    aria-controls={panel}
    title={value === '' ? undefined : value}
    {disabled}
    onclick={() => void toggle()}
  >
    <span class="v" class:mono={shown === value} class:none={value === ''}>{value === '' ? none : shown}</span>
    <span class="chev" aria-hidden="true"><Icon name="chevronDown" size={12} /></span>
  </button>

  {#if open}
    <div class="route-pop" class:end class:up bind:this={panelEl} id={panel} role="group" aria-label={label}>
      {#if filterable}
        <input
          class="route-search"
          type="text"
          aria-label={searchPlaceholder}
          placeholder={searchPlaceholder}
          bind:this={box}
          bind:value={filter}
          oninput={() => (active = 0)}
          onkeydown={keyed}
        />
      {/if}
      <ul class="options" role="listbox" aria-label={label}>
        {#each visible as choice, index (choice.value)}
          <li>
            <button
              class="opt"
              class:active={index === activeIndex}
              type="button"
              role="option"
              aria-selected={choice.value === value}
              onclick={() => choose(choice.value)}
            >
              <span class:mono={choice.label === undefined}>{choiceLabel(choice)}</span>
              {#if choice.hint !== undefined}
                <span class="hint">{choice.hint}</span>
              {/if}
            </button>
          </li>
        {/each}
        {#if choices.length === 0}
          <li class="empty">{empty}</li>
        {:else if visible.length === 0}
          <li class="empty">{noMatch}</li>
        {/if}
      </ul>
      <button class="clear" type="button" onclick={clear}>{clearLabel}</button>
    </div>
  {/if}
</div>

<style>
  /* The artboard's `.cellpop`: the field and its popover, the popover over the
     row rather than inside it. One rule per LINE - not per declaration - because
     this component sits at the eslint 200-code-line budget the house keeps. */
  .cell { position: relative; min-width: 0; flex: 1 1 auto; }
  .field { display: flex; align-items: center; gap: 6px; width: 100%; min-width: 0; padding: 5px 6px; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--text); font-size: 13.5px; cursor: pointer; text-align: left; }
  .field:hover:not(:disabled) { border-color: var(--border); background: var(--surface2); }
  .field:disabled { color: var(--muted); cursor: default; }
  .v { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .v.none { color: var(--faint); }
  .chev { display: inline-flex; color: var(--faint); font-size: 10px; }
  .mono { font-family: ui-monospace, 'Cascadia Code', Consolas, monospace; font-size: 13px; }
  .route-pop { position: absolute; z-index: 20; top: calc(100% + 4px); left: 0; min-width: 260px; max-height: 280px; padding: 4px; overflow: auto; border: 1px solid var(--border); border-radius: 8px; background: var(--surface); box-shadow: 0 12px 28px rgb(0 0 0 / 45%); }
  .route-pop.end { left: auto; right: 0; }
  .route-pop.up { top: auto; bottom: calc(100% + 4px); }
  .options { margin: 0; padding: 0; list-style: none; }
  .opt { display: flex; align-items: baseline; gap: 8px; width: 100%; padding: 5px 7px; border: 0; border-radius: 6px; background: transparent; color: var(--text); font-size: 13px; cursor: pointer; text-align: left; }
  .opt:hover { background: var(--tint); }
  .opt[aria-selected='true'] { background: var(--tint); color: var(--accent); }
  /* The row the arrows moved to: the composer's own highlight (a filled row), so
     a keyboard user sees where Enter would land. */
  .opt.active { background: var(--surface2); }
  /* The composer's field, mirrored from app.css `.popover .filter` under this
     component's OWN class: the sizes travel, the global name does not. */
  .route-search { box-sizing: border-box; width: 100%; margin: 2px 0; padding: 6px 8px; border: 1px solid var(--border); border-radius: 8px; background: transparent; color: var(--text); font: inherit; font-size: 13px; outline: none; }
  .route-search:focus { border-color: var(--accent); }
  .hint { color: var(--faint); font-size: 12px; }
  .empty { padding: 5px 7px; color: var(--muted); font-size: 13px; }
  .clear { width: 100%; margin-top: 2px; padding: 5px 7px; border: 0; border-top: 1px solid var(--border); border-radius: 0 0 6px 6px; background: transparent; color: var(--muted); cursor: pointer; font-size: 13px; text-align: left; }
  .clear:hover { color: var(--text); }
</style>

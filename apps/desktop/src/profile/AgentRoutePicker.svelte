<script lang="ts">
  import Icon from '../icons/Icon.svelte'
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
  // The panel's class is its own (`route-pop`), never `.popover`: app.css has a GLOBAL
  // `.popover` (the composer's picker) whose `bottom` and `right` also applied here, and
  // with `top` and `bottom` both set the panel collapsed to a bar with no options (the
  // maintainer's real window, 2026-12-12).
  let {
    label,
    value,
    none,
    choices,
    empty,
    clearLabel,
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
    choices: { value: string; hint?: string }[]
    /** One line for a cell that has nothing to offer (a catalog that is empty). */
    empty: string
    /** The action that empties the cell, beside the choices. */
    clearLabel: string
    /** A save is in flight for this chat: the cell opens nothing. */
    disabled?: boolean
    /** The user chose `value`. */
    onPick: (value: string) => void
    /** The user emptied the cell. */
    onClear: () => void
  } = $props()

  /** Whether the picker is open. Closed until the cell is clicked. */
  let open = $state(false)

  /**
   * The id the cell points at with `aria-controls`. One counter per instance:
   * a page may draw a whole table of these, and two cells may never claim the
   * same id.
   */
  const panel = `agent-picker-${next++}`

  /** The cell the picker belongs to, for the key that closes it from anywhere. */
  let field: HTMLButtonElement | null = $state(null)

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

<div class="cell">
  <button
    bind:this={field}
    class="field"
    type="button"
    aria-label={label}
    aria-expanded={open}
    aria-controls={panel}
    {disabled}
    onclick={() => (open = disabled ? false : !open)}
  >
    <span class="v mono" class:none={value === ''}>{value === '' ? none : value}</span>
    <span class="chev" aria-hidden="true"><Icon name="chevronDown" size={12} /></span>
  </button>

  {#if open}
    <div class="route-pop" id={panel} role="group" aria-label={label}>
      <ul class="options" role="listbox" aria-label={label}>
        {#each choices as choice (choice.value)}
          <li>
            <button
              class="opt"
              type="button"
              role="option"
              aria-selected={choice.value === value}
              onclick={() => choose(choice.value)}
            >
              <span class="mono">{choice.value}</span>
              {#if choice.hint !== undefined}
                <span class="hint">{choice.hint}</span>
              {/if}
            </button>
          </li>
        {:else}
          <li class="empty">{empty}</li>
        {/each}
      </ul>
      <button class="clear" type="button" onclick={clear}>{clearLabel}</button>
    </div>
  {/if}
</div>

<style>
  /* The artboard's `.cellpop`: the field and its popover, the popover over the
     row rather than inside it. */
  .cell {
    position: relative;
  }

  .field {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 4px 6px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--text);
    cursor: pointer;
    text-align: left;
  }

  .field:hover:not(:disabled) {
    border-color: var(--border);
    background: var(--surface2);
  }

  .field:disabled {
    color: var(--muted);
    cursor: default;
  }

  .v {
    flex: 1 1 auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .v.none {
    color: var(--faint);
  }

  .chev {
    display: inline-flex;
    color: var(--faint);
    font-size: 10px;
  }

  .mono {
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    font-size: 12px;
  }

  .route-pop {
    position: absolute;
    z-index: 20;
    top: calc(100% + 4px);
    left: 0;
    min-width: 260px;
    max-height: 280px;
    padding: 4px;
    overflow: auto;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface);
    box-shadow: 0 12px 28px rgb(0 0 0 / 45%);
  }

  .options {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .opt {
    display: flex;
    align-items: baseline;
    gap: 8px;
    width: 100%;
    padding: 5px 7px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text);
    cursor: pointer;
    text-align: left;
  }

  .opt:hover {
    background: var(--tint);
  }

  .opt[aria-selected='true'] {
    background: var(--tint);
    color: var(--accent);
  }

  .hint {
    color: var(--faint);
    font-size: 11px;
  }

  .empty {
    padding: 5px 7px;
    color: var(--muted);
    font-size: 12px;
  }

  .clear {
    width: 100%;
    margin-top: 2px;
    padding: 5px 7px;
    border: 0;
    border-top: 1px solid var(--border);
    border-radius: 0 0 6px 6px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    font-size: 12px;
    text-align: left;
  }

  .clear:hover {
    color: var(--text);
  }
</style>

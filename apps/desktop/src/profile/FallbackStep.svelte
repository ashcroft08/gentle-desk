<script lang="ts">
  // ONE step of a profile's fallback (profile-management T6a, L15): its name -
  // "Fallback" for the first one, "Fallback 2", "Fallback 3"... for the rest - and
  // its two cells, which are the SAME pickers the chat uses for a model and an
  // effort, never a free-text input. The arrows reorder the step within the
  // owner's chain, and the cross removes it, never below one.
  //
  // The step writes nothing: it answers the section with the edit it was given, and
  // the section's own Save is what asks the shell. Every action has its own
  // accessible name, so a screen reader reads which step it moves or removes.
  import type { ModelChoiceView as Model } from '../contract/bindings'
  import { THINKING_LEVELS, modelChoices, type AgentDraft } from './agent-draft'
  import AgentRoutePicker from './AgentRoutePicker.svelte'
  import type { ProfileCopy } from './copy'

  let {
    index,
    total,
    step,
    copy,
    models = [],
    saving = false,
    onEdit,
    onMove,
    onRemove,
  }: {
    /** The step's 1-based place in the chain, which is also its name. */
    index: number
    /** How many steps the chain holds right now. */
    total: number
    /** The step as the draft holds it: both cells are text, `''` is no value. */
    step: AgentDraft
    copy: ProfileCopy
    /** The model catalog the composer's chip pushed. */
    models?: Model[]
    /** A write is in flight: every cell and action is disabled. */
    saving?: boolean
    /** One cell changed: `model` or `thinking`. */
    onEdit: (field: 'model' | 'thinking', value: string) => void
    /** Moves this step by one place (`-1` up, `1` down). */
    onMove: (by: -1 | 1) => void
    /** Removes this step from the chain. */
    onRemove: () => void
  } = $props()

  /** The model cell's choices: the catalog, its name drawn and its id stored. */
  const catalog = $derived(modelChoices(models))

  /** The thinking cell's choices: the seven efforts gentle-pi writes. */
  const levels = THINKING_LEVELS.map((level) => ({ value: level }))
</script>

<li class="pvstep">
  <span class="pvstepn">{copy.fallbackStep(index)}</span>
  <div class="pvdcell pvmodel">
    <AgentRoutePicker
      label={copy.fallbackModel(index)}
      value={step.model}
      none={copy.agentNone}
      choices={catalog}
      empty={copy.agentNoCatalog}
      clearLabel={copy.agentClearModel}
      filterable
      searchPlaceholder={copy.agentModelSearch}
      noMatch={copy.agentModelNoMatch}
      disabled={saving}
      onPick={(picked) => onEdit('model', picked)}
      onClear={() => onEdit('model', '')}
    />
  </div>
  <div class="pvdcell pvthink">
    <AgentRoutePicker
      label={copy.fallbackThinking(index)}
      value={step.thinking}
      none={copy.agentNone}
      choices={levels}
      empty={copy.agentNoCatalog}
      clearLabel={copy.agentClearThinking}
      disabled={saving}
      onPick={(picked) => onEdit('thinking', picked)}
      onClear={() => onEdit('thinking', '')}
    />
  </div>
  <button
    class="pvicon"
    type="button"
    aria-label={copy.chainMoveUp(index)}
    disabled={saving || index === 1}
    onclick={() => onMove(-1)}>↑</button
  >
  <button
    class="pvicon"
    type="button"
    aria-label={copy.chainMoveDown(index)}
    disabled={saving || index === total}
    onclick={() => onMove(1)}>↓</button
  >
  <button
    class="pvicon"
    type="button"
    aria-label={copy.chainRemoveStep(index)}
    disabled={saving || total <= 1}
    onclick={onRemove}>×</button
  >
</li>

<style>
  /* The artboard's `.step`: the name's fixed column, the two cells, the actions. */
  .pvstep {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .pvstepn {
    width: 78px;
    flex: none;
    color: var(--faint);
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    font-size: 12px;
    font-weight: 600;
  }

  .pvdcell {
    position: relative;
    min-width: 0;
  }

  .pvmodel {
    flex: 1 1 0;
    min-width: 0;
  }

  .pvthink {
    flex: 0 0 112px;
    min-width: 0;
  }

  .pvicon {
    flex: none;
    display: inline-grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: transparent;
    color: var(--muted);
    font-size: 11px;
    line-height: 1;
    cursor: pointer;
  }

  .pvicon:hover:not(:disabled) {
    background: var(--surface2);
    color: var(--text);
  }

  .pvicon:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .pvicon:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }
</style>

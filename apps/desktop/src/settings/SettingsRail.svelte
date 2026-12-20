<script lang="ts">
  // The Settings rail (settings-improvements S2 extraction): the section entries a
  // query leaves, and under them the matching CONTROL rows. The dialog keeps the
  // state; this component draws it and reports a pick. The rail is still one
  // vertical tablist with one tab stop, and a control row is a plain button, so
  // both stay keyboard reachable.
  import type { LanguageView, UpdatesView_Serialize as UpdatesView } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import type { ControlEntry } from './control-index'
  import { controlResultLabel } from './control-index'
  import type { SettingsCopy } from './copy'
  import RailDot from './RailDot.svelte'
  import {
    PANEL_ID,
    RAIL_NOTE_ID,
    SECTIONS,
    TAB_IDS,
    railNote,
    type Section,
    type SectionEntry,
  } from './sections'

  let {
    rail,
    selected,
    tabStop,
    copy,
    updates,
    language,
    controlResults,
    onselect,
    onkey,
    oncontrol,
  }: {
    rail: SectionEntry[]
    selected: Section
    tabStop: Section | null
    copy: SettingsCopy
    updates: UpdatesView | null
    language: LanguageView
    controlResults: ControlEntry[]
    onselect: (id: Section) => void
    onkey: (event: KeyboardEvent, from: Section) => void
    oncontrol: (entry: ControlEntry) => void
  } = $props()

  function sectionIcon(id: Section) {
    return SECTIONS.find((entry) => entry.id === id)?.icon ?? 'settings'
  }
</script>

{#if rail.length > 0}
  <!-- One entry per section the query reaches, the selected one highlighted. The
       entry's word is its name; the glyph is decoration. -->
  <div class="settings-rail" role="tablist" aria-label={copy.railLabel} aria-orientation="vertical">
    {#each rail as entry (entry.id)}
      {@const note = railNote(entry.id, updates, copy)}
      <button
        type="button"
        role="tab"
        id={TAB_IDS[entry.id]}
        aria-controls={PANEL_ID}
        aria-selected={selected === entry.id}
        aria-describedby={note === null ? undefined : RAIL_NOTE_ID}
        tabindex={entry.id === tabStop ? 0 : -1}
        onclick={() => onselect(entry.id)}
        onkeydown={(event) => onkey(event, entry.id)}
      >
        <Icon name={entry.icon} size={16} />
        <span>{copy.titles[entry.id]}</span>
        {#if note !== null}<RailDot />{/if}
      </button>
    {/each}
  </div>
  <span class="settings-rail-note" id={RAIL_NOTE_ID}>{copy.updateWaiting}</span>
{:else}
  <!-- One quiet line instead of an empty rail: the pane keeps the section the user opened. -->
  <p class="settings-none">{copy.noMatches}</p>
{/if}

{#if controlResults.length > 0}
  <!-- The CONTROL results: one row per matching setting, named "Section › Control",
       drawn beside the section matches. A pick opens its section and lands on the
       control itself. -->
  <div class="settings-results" role="group" aria-label={copy.controlResults}>
    {#each controlResults as entry (entry.id)}
      <button type="button" class="settings-result" onclick={() => oncontrol(entry)}>
        <Icon name={sectionIcon(entry.section)} size={14} />
        <span>{controlResultLabel(entry, copy.titles, language)}</span>
      </button>
    {/each}
  </div>
{/if}

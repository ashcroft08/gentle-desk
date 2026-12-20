<script lang="ts">
  // The Settings dialog (settings-dialog S2-S6, L4; 0.1.12 S1-S7; 0.2.0 S2/S4;
  // settings-improvements T2): a rail of sections on the left and the selected
  // section's content in the pane on the right. The rail is a vertical tablist,
  // the chat header's pattern: one entry is the tab stop and the arrow keys, Home
  // and End walk the rail. Only the selected section is drawn, so nothing
  // off-screen can take a key, and a pane that reads the machine (Account) only
  // starts reading when it is the one on screen.
  //
  // The field above the rail searches BOTH the sections and their CONTROLS
  // (settings-improvements S2): the sections filter on title, hint and keywords,
  // while each matching control draws as "Section › Control". Picking a control
  // empties the field, opens its section and lands the focus on the control.
  // Escape in the field clears the query and nothing else.
  //
  // ONE read per open (settings-snapshot): the card asks for the whole plain data
  // of every section once and each page draws from that one object instead of
  // fetching for itself. "Check again" asks for the same one load again,
  // coalesced, so a burst of asks is one extra load. Closing sends nothing: each
  // section persists through the command it already had.
  import { Dialog } from 'bits-ui'
  import { tick } from 'svelte'
  import type {
    AuthView_Serialize as AuthView,
    EditorPrefsView,
    NotificationsMode,
    PhoneView_Serialize as PhoneView,
    TerminalPrefsView,
    UpdateRunView_Serialize as UpdateRunView,
    UpdatesView_Serialize as UpdatesView,
  } from '../contract/bindings'
  import type { Appearance } from './appearance'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import SettingsPane from './SettingsPane.svelte'
  import SettingsRail from './SettingsRail.svelte'
  import { matchingControls } from './control-index'
  import { settingsCopy } from './copy'
  import { focusSettingControl } from './focus-control'
  import { DEFAULT_EDITOR_PREFS, DEFAULT_TERMINAL_PREFS } from './prefs'
  import { visibleSections } from './search'
  import { createSettingsRead } from './snapshot.svelte'
  import { updatesDrawn } from './updates'
  import { DEFAULT_SECTION, PANEL_ID, TAB_IDS, sectionAfter, type Section } from './sections'

  let {
    open = $bindable(false),
    appearance,
    notifications,
    phone = null,
    version = null, auth = null,
    updates = null,
    updateRun = null,
    terminalPrefs = DEFAULT_TERMINAL_PREFS,
    editorPrefs = DEFAULT_EDITOR_PREFS,
    openChats = 0, workingChats = 0,
  }: {
    /** Whether the dialog is open. */
    open?: boolean
    /** The Appearance section's live slice: theme, family and base text size. */
    appearance: Appearance
    /** The live notifications mode, from the push. */
    notifications: NotificationsMode
    /** The phone's access slice, from the live push. */
    phone?: PhoneView | null
    /** The version this run runs as, or null while the bridge named none. */
    version?: string | null
    /** The Account pane's names, until the one read of this open answers. */
    auth?: AuthView | null
    /** The Updates slice, until the one read of this open answers. */
    updates?: UpdatesView | null
    /** The live in-app update run slice. */
    updateRun?: UpdateRunView | null
    /** The Terminal preferences the app holds (settings-improvements T2), live. */
    terminalPrefs?: TerminalPrefsView
    /** The Files / Editor preferences the app holds, live. */
    editorPrefs?: EditorPrefsView
    /** How many chats are open and how many are mid-turn. */
    openChats?: number; workingChats?: number
  } = $props()

  /** The section the pane draws: the first in the rail on open. */
  let selected = $state<Section>(DEFAULT_SECTION)

  /** What the search field holds; it narrows the results and nothing else. */
  let query = $state('')

  /** The one read of this open, asked again by every "Check again". */
  const read = createSettingsRead()

  $effect(() => {
    if (!open) return
    return read.start()
  })

  /** Asks for the one read again: what every section's "Check again" calls. */
  function again(): void {
    read.again()
  }

  /** The pane's auth data: the one read when it answered, the push before that. */
  const authView = $derived(read.snapshot?.auth ?? auth)

  /** The Updates slice the section and the rail both draw, one expression. */
  const updatesView = $derived(updatesDrawn(updates, read.snapshot?.updates ?? null))

  /** Whether a load the user asked for is in flight. */
  const rechecking = $derived(read.busy && read.snapshot !== null)

  /** The rail's own words in the language the app holds. */
  const copy = $derived(settingsCopy(language.current))

  /** The section entries the rail draws: every one while the field is empty. */
  const drawn = $derived(visibleSections(copy, query))

  /** The CONTROL rows the query reaches; empty while the field is empty. */
  const controlResults = $derived(matchingControls(query, copy.titles))

  /** The entry that takes the tab, so the rail stays reachable while filtering. */
  const tabStop = $derived(
    drawn.some((entry) => entry.id === selected) ? selected : (drawn[0]?.id ?? null),
  )

  /** The rail's title per section: the entry's word is the pane's heading. */
  const title = $derived(copy.titles[selected])

  /**
   * A control result's pick: the query empties, its section opens, and the
   * control itself is scrolled to and focused once the pane is drawn.
   */
  async function openControl(entry: { section: Section; targetId: string }): Promise<void> {
    query = ''
    selected = entry.section
    await tick()
    focusSettingControl(entry.targetId)
  }

  /** The dialog opens on the selected rail entry, not on the search field. */
  function opened(event: Event): void {
    event.preventDefault()
    document.getElementById(TAB_IDS[selected])?.focus()
  }

  /** A key that walks the rail also selects the entry it lands on, and focuses it. */
  function keyed(event: KeyboardEvent, from: Section): void {
    const next = sectionAfter(event.key, from, drawn)
    if (next === null) return
    event.preventDefault()
    selected = next
    document.getElementById(TAB_IDS[next])?.focus()
  }

  /** Escape in the field empties it and stops there; with nothing to clear it closes. */
  function searchKeys(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || query === '') return
    event.preventDefault()
    event.stopPropagation()
    query = ''
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Portal>
    <Dialog.Overlay class="ovl" />
    <!-- A press on the backdrop does NOT close the dialog: closing is the Close
         button's job (and Escape's, which the primitive keeps for the keyboard). -->
    <Dialog.Content class="dlg settings" interactOutsideBehavior="ignore" onOpenAutoFocus={opened}>
      <div class="settings-body">
        <div class="settings-side">
          <Dialog.Title class="dt">{copy.settings}</Dialog.Title>
          <div class="settings-find">
            <Icon name="search" size={14} />
            <input
              type="search"
              aria-label={copy.searchLabel}
              placeholder={copy.searchPlaceholder}
              bind:value={query}
              onkeydown={searchKeys}
            />
          </div>
          <SettingsRail
            rail={drawn}
            {selected}
            {tabStop}
            {copy}
            updates={updatesView}
            language={language.current}
            {controlResults}
            onselect={(id) => (selected = id)}
            onkey={keyed}
            oncontrol={(entry) => void openControl(entry)}
          />
        </div>

        <div class="settings-main">
          <div class="settings-pane" role="tabpanel" id={PANEL_ID} aria-labelledby={TAB_IDS[selected]}>
            <SettingsPane
              {selected}
              {title}
              hint={copy.hints[selected]}
              {appearance}
              {terminalPrefs}
              {editorPrefs}
              updates={updatesView}
              {updateRun}
              {openChats}
              {workingChats}
              {rechecking}
              onRefresh={again}
              general={read.snapshot?.general ?? null}
              auth={authView}
              {notifications}
              {phone}
              {version}
              configFolder={read.snapshot?.config_folder ?? null}
              onShown={() => (open = false)}
            />
          </div>

          <div class="acts">
            <Dialog.Close class="btn" type="button">{copy.close}</Dialog.Close>
          </div>
        </div>
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

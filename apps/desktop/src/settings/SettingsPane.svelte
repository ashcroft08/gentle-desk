<script lang="ts">
  // The selected Settings section (settings-improvements S2 extraction): the
  // heading, its hint and the one pane the rail picked. The dialog's ONE read and
  // its live slices are handed down; this component owns no read of its own.
  import { Dialog } from 'bits-ui'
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
  import AccountPane from './AccountPane.svelte'
  import AboutPane from './AboutPane.svelte'
  import DataPane from './DataPane.svelte'
  import FilesPane from './FilesPane.svelte'
  import FontCards from './FontCards.svelte'
  import GeneralPane from './GeneralPane.svelte'
  import LanguagePane from './LanguagePane.svelte'
  import NotificationsPane from './NotificationsPane.svelte'
  import PackagesPane from './PackagesPane.svelte'
  import PhonePane from './PhonePane.svelte'
  import TerminalPane from './TerminalPane.svelte'
  import { OFF_PHONE } from './phone-slice'
  import ThemeCards from './ThemeCards.svelte'
  import UpdatesPane from './UpdatesPane.svelte'
  import type { Section } from './sections'
  import type { GeneralView_Serialize as GeneralView } from '../contract/bindings'

  let {
    selected,
    title,
    hint,
    appearance,
    terminalPrefs,
    editorPrefs,
    updates,
    updateRun,
    openChats,
    workingChats,
    rechecking,
    onRefresh,
    general,
    auth,
    notifications,
    phone,
    version,
    configFolder,
    onShown,
  }: {
    selected: Section
    title: string
    hint: string
    appearance: Appearance
    terminalPrefs: TerminalPrefsView
    editorPrefs: EditorPrefsView
    updates: UpdatesView | null
    updateRun: UpdateRunView | null
    openChats: number
    workingChats: number
    rechecking: boolean
    onRefresh: () => void
    general: GeneralView | null
    auth: AuthView | null
    notifications: NotificationsMode
    phone: PhoneView | null
    version: string | null
    configFolder: string | null
    onShown: () => void
  } = $props()
</script>

<!-- Keyed on the section, so the body fades in on each switch: the swap is a calm
     step, never a jump. -->
{#key selected}
  <div class="pane-body">
    <h3>{title}</h3>
    <Dialog.Description class="hint">{hint}</Dialog.Description>

    {#if selected === 'appearance'}
      <ThemeCards theme={appearance.theme} />
      <FontCards font={appearance.font} font_size={appearance.font_size} />
    {:else if selected === 'terminal'}
      <TerminalPane prefs={terminalPrefs} />
    {:else if selected === 'files'}
      <FilesPane prefs={editorPrefs} />
    {:else if selected === 'updates'}
      <UpdatesPane updates={updates} {updateRun} {openChats} {workingChats} refreshing={rechecking} onRefresh={onRefresh} />
    {:else if selected === 'packages'}
      <PackagesPane {updateRun} />
    {:else if selected === 'general'}
      <GeneralPane general={general} refreshing={rechecking} onRefresh={onRefresh} {updateRun} />
    {:else if selected === 'account'}
      <AccountPane auth={auth} onRefresh={onRefresh} />
    {:else if selected === 'language'}
      <LanguagePane />
    {:else if selected === 'notifications'}
      <NotificationsPane {notifications} />
    {:else if selected === 'phone'}
      <PhonePane phone={phone ?? OFF_PHONE} />
    {:else if selected === 'data'}
      <DataPane configFolder={configFolder} />
    {:else}
      <AboutPane version={version} updates={updates} onShown={onShown} />
    {/if}
  </div>
{/key}

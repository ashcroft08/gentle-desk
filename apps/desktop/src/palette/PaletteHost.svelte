<script lang="ts">
  import { addWorkspace, dispatchIntent } from '../bridge'
  import { setLanguage } from '../i18n/language.svelte'
  import { openNotificationsPane, openSettingsSection, toggleTheme } from './actions'
  import CommandPalette from './CommandPalette.svelte'
  import type { PaletteActionId } from './model'

  type PaletteShell = {
    state: { settingsOpen: boolean; engramOpen: boolean }
    openInPanel: (path: string) => void
    openAgents: () => void
    toggleSidebar: () => void
  }
  type PaletteSurfaces = {
    state: { usageOpen: boolean; profileOpen: boolean }
    toggleUsage: () => void
    toggleProfile: () => void
  }

  let {
    shell,
    surfaces,
    folder = null,
    hasChat = false,
    newChatPath = null,
  }: {
    shell: PaletteShell
    surfaces: PaletteSurfaces
    folder?: string | null
    hasChat?: boolean
    newChatPath?: string | null
  } = $props()

  function onChat(id: string): void {
    void dispatchIntent({ type: 'OpenChat', data: { chat_id: id } })
  }

  function onWorkspace(path: string): void {
    void dispatchIntent({ type: 'NewChatInWorkspace', data: { path } })
  }

  function onAction(id: PaletteActionId): void {
    if (id === 'new-chat') {
      if (newChatPath !== null)
        void dispatchIntent({ type: 'NewChatInWorkspace', data: { path: newChatPath } })
    } else if (id === 'add-workspace') void addWorkspace()
    else if (id === 'settings') shell.state.settingsOpen = true
    else if (id === 'settings-terminal')
      void openSettingsSection('terminal', () => (shell.state.settingsOpen = true))
    else if (id === 'settings-files')
      void openSettingsSection('files', () => (shell.state.settingsOpen = true))
    else if (id === 'settings-data')
      void openSettingsSection('data', () => (shell.state.settingsOpen = true))
    else if (id === 'notifications')
      void openNotificationsPane(() => (shell.state.settingsOpen = true))
    else if (id === 'agents') shell.openAgents()
    else if (id === 'usage') {
      if (!surfaces.state.usageOpen) surfaces.toggleUsage()
    } else if (id === 'profile') {
      if (!surfaces.state.profileOpen) surfaces.toggleProfile()
    } else if (id === 'engram') shell.state.engramOpen = true
    else if (id === 'toggle-theme') toggleTheme()
    else if (id === 'language-en') setLanguage('en')
    else if (id === 'language-es') setLanguage('es')
    else if (id === 'toggle-sidebar') shell.toggleSidebar()
  }
</script>

<CommandPalette {folder} {hasChat} {newChatPath} {onChat} {onWorkspace} onFile={shell.openInPanel} {onAction} />

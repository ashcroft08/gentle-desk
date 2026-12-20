// The concatenated source of the desktop stylesheets in cascade order
// (css-split T1): app.css imports these same files in the same order, and
// the style tests read this aggregate so their rules stay readable as text.
// Keep SHEETS in the order of the @import lines in app.css.
import shell from './shell.css?raw'
import chat_layout from './chat-layout.css?raw'
import thread from './thread.css?raw'
import composer from './composer.css?raw'
import welcome_dialogs from './welcome-dialogs.css?raw'
import settings from './settings.css?raw'
import settings_panes from './settings-panes.css?raw'
import tree_status from './tree-status.css?raw'
import overlays from './overlays.css?raw'
import panel from './panel.css?raw'
import settings_packages from './settings-packages.css?raw'
import settings_prefs from './settings-prefs.css?raw'
import files from './files.css?raw'
import agents from './agents.css?raw'
import notifications from './notifications.css?raw'

export const SHEETS = [
  ['shell.css', shell],
  ['chat-layout.css', chat_layout],
  ['thread.css', thread],
  ['composer.css', composer],
  ['welcome-dialogs.css', welcome_dialogs],
  ['settings.css', settings],
  ['settings-panes.css', settings_panes],
  ['tree-status.css', tree_status],
  ['overlays.css', overlays],
  ['panel.css', panel],
  ['settings-packages.css', settings_packages],
  ['settings-prefs.css', settings_prefs],
  ['files.css', files],
  ['agents.css', agents],
  ['notifications.css', notifications],
] as const

export const APP_CSS = SHEETS.map(([, css]) => css).join('\n')

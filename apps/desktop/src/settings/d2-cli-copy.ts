// The optional D2 CLI card's own words (odd/tasks/diagram-tool.md, T4): the
// install command, its consent line and the three probe states, in both
// languages. Neutral Spanish like the other settings dictionaries.
import type { LanguageView, ToolState } from '../contract/bindings'

export interface D2CliCopy {
  title: string
  hint: string
  /** The exact command the Install button runs, drawn in `<code>`. */
  command: string
  checking: string
  state: Record<ToolState, string>
  install: string
  recheck: string
  /** What pressing Install does, and that nothing is installed on its own. */
  consent: string
  /** After the terminal opened: what to do once winget finishes. */
  afterInstall: string
}

const COMMAND =
  'winget install -e --id Terrastruct.D2 --accept-source-agreements --accept-package-agreements'

const ENGLISH: D2CliCopy = {
  title: 'D2 CLI (optional)',
  hint: 'For PDF and ASCII export from the command line. Gentle Desk already draws diagrams in the app without it.',
  command: COMMAND,
  checking: 'Checking D2 CLI...',
  state: { Installed: 'Installed', Missing: 'Not installed', Unreadable: 'Could not read' },
  install: 'Install D2',
  recheck: 'Recheck D2',
  consent:
    'Opens a terminal window with that exact command. Gentle Desk never installs it on its own.',
  afterInstall: 'When the terminal finishes, press Recheck D2.',
}

const SPANISH: D2CliCopy = {
  title: 'D2 CLI (opcional)',
  hint: 'Para exportar a PDF y ASCII desde la terminal. Gentle Desk ya dibuja los diagramas en la app sin esto.',
  command: COMMAND,
  checking: 'Comprobando D2 CLI...',
  state: { Installed: 'Instalada', Missing: 'No instalada', Unreadable: 'No se pudo leer' },
  install: 'Instalar D2',
  recheck: 'Comprobar D2',
  consent:
    'Abre una ventana de terminal con ese comando exacto. Gentle Desk no la instala por su cuenta.',
  afterInstall: 'Cuando termine la terminal, pulsa Comprobar D2.',
}

export function d2CliCopy(language: LanguageView): D2CliCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

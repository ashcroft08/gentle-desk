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
    'Runs winget inside Gentle Desk and shows the output here. Nothing is installed until you press Install D2.',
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
    'Ejecuta winget dentro de Gentle Desk y muestra la salida aquí. No se instala nada hasta que pulses Instalar D2.',
}

export function d2CliCopy(language: LanguageView): D2CliCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

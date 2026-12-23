// The optional D2 CLI card's own words (odd/tasks/diagram-tool.md, T4): its
// consent line and the three probe states, in both languages. Neutral Spanish
// like the other settings dictionaries. The install command itself is not here:
// it depends on the machine's OS and travels in the probe's own view.
import type { LanguageView, ToolState } from '../contract/bindings'

export interface D2CliCopy {
  title: string
  hint: string
  checking: string
  state: Record<ToolState, string>
  install: string
  recheck: string
  /** What pressing Install does, and that nothing is installed on its own. */
  consent: string
}

const ENGLISH: D2CliCopy = {
  title: 'D2 CLI (optional)',
  hint: 'For PDF and ASCII export from the command line. Gentle Desk already draws diagrams in the app without it.',
  checking: 'Checking D2 CLI...',
  state: { Installed: 'Installed', Missing: 'Not installed', Unreadable: 'Could not read' },
  install: 'Install D2',
  recheck: 'Recheck D2',
  consent:
    'Runs this machine\'s D2 installer inside Gentle Desk and shows the output here. Nothing is installed until you press Install D2.',
}

const SPANISH: D2CliCopy = {
  title: 'D2 CLI (opcional)',
  hint: 'Para exportar a PDF y ASCII desde la terminal. Gentle Desk ya dibuja los diagramas en la app sin esto.',
  checking: 'Comprobando D2 CLI...',
  state: { Installed: 'Instalada', Missing: 'No instalada', Unreadable: 'No se pudo leer' },
  install: 'Instalar D2',
  recheck: 'Comprobar D2',
  consent:
    'Ejecuta el instalador de D2 de este sistema dentro de Gentle Desk y muestra la salida aquí. No se instala nada hasta que pulses Instalar D2.',
}

export function d2CliCopy(language: LanguageView): D2CliCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

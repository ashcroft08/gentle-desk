// The Settings search's CONTROL index (settings-improvements S2): the individual
// controls a user may look up, each with the section it lives in, the words that
// reach it in both languages, and the DOM id its control carries so a pick can
// scroll to and focus it.
//
// The rail's own search (`search.ts`) answers by SECTION; this module answers by
// CONTROL, and the dialog draws both when a query is typed: "Notificaciones ›
// Sonido de fallo" is one row here and opens that section at that row.
//
// The labels are words the app DRAWS, so they are written in both languages here
// - the index has to answer a Spanish query while the dialog is drawn in English,
// which a per-language dictionary cannot do. Case and accents fold through
// `fold`, the same rule the section search uses.
import type { LanguageView } from '../contract/bindings'
import type { Section } from './sections'
import { fold } from './search'

/** One control the search may find: its own name in both languages and its DOM id. */
export interface ControlEntry {
  id: string
  section: Section
  /** The id the control carries in the pane, which a pick focuses. */
  targetId: string
  en: string
  es: string
  /** Extra words the control does not draw, in both languages. */
  keywords?: readonly string[]
}

const entry = (
  id: string,
  section: Section,
  en: string,
  es: string,
  keywords: readonly string[] = [],
): ControlEntry => ({ id, section, targetId: `settings-control-${id}`, en, es, keywords })

/** Every indexed control, in the order the dialog's panes draw them. */
export const CONTROL_INDEX: ControlEntry[] = [
  entry('theme', 'appearance', 'Theme', 'Tema'),
  entry('font', 'appearance', 'Interface font', 'Fuente de la interfaz', ['letter', 'family', 'letra', 'familia']),
  entry('font-size', 'appearance', 'Text size', 'Tamaño del texto', ['size', 'tamaño', 'zoom']),
  entry('terminal-shell', 'terminal', 'Default shell', 'Shell predeterminado', ['pwsh', 'powershell', 'cmd', 'git bash', 'bash', 'auto']),
  entry('terminal-font', 'terminal', 'Terminal font size', 'Tamaño de letra de la terminal', ['font', 'size', 'fuente', 'tamaño']),
  entry('terminal-scrollback', 'terminal', 'Scrollback', 'Desplazamiento', ['history', 'lines', 'historial', 'líneas']),
  entry('terminal-blink', 'terminal', 'Blinking cursor', 'Cursor parpadeante', ['cursor', 'blink', 'parpadeo']),
  entry('terminal-cursor', 'terminal', 'Cursor style', 'Estilo del cursor', ['block', 'underline', 'bar', 'bloque', 'subrayado', 'barra']),
  entry('terminal-rightclick', 'terminal', 'Right-click behavior', 'Comportamiento del clic derecho', ['smart', 'paste', 'copy', 'pegar', 'copiar', 'inteligente']),
  entry('terminal-reset', 'terminal', 'Reset terminal preferences', 'Restablecer preferencias de terminal', ['defaults', 'predeterminado']),
  entry('files-markdown', 'files', 'Markdown view', 'Vista de markdown', ['preview', 'split', 'edit', 'vista', 'dividida', 'editar']),
  entry('files-font', 'files', 'Editor font size', 'Tamaño de letra del editor', ['font', 'size', 'fuente', 'tamaño']),
  entry('files-tabsize', 'files', 'Tab size', 'Tamaño de tabulación', ['indent', 'spaces', 'sangría', 'espacios']),
  entry('files-wrap', 'files', 'Word wrap', 'Ajuste de línea', ['wrap', 'line', 'línea']),
  entry('files-highlight', 'files', 'Large-file highlight threshold', 'Umbral de resaltado para archivos grandes', ['highlight', 'large file', 'kb', 'resaltado', 'archivo grande', 'umbral']),
  entry('files-reset', 'files', 'Reset editor preferences', 'Restablecer preferencias del editor', ['defaults', 'predeterminado']),
  entry('updates-check', 'updates', 'Check again', 'Comprobar de nuevo', ['check', 'update', 'comprobar', 'actualización']),
  entry('updates-skip', 'updates', 'Skip this version', 'Omitir esta versión', ['skip', 'ignore', 'omitir', 'ignorar']),
  entry('packages-install', 'packages', 'Install package', 'Instalar paquete', ['pi', 'npm', 'extension', 'extensión']),
  entry('account-login', 'account', 'Open shell to sign in or out', 'Abrir el shell para iniciar o cerrar sesión', ['login', 'logout', 'iniciar', 'cerrar']),
  entry('account-refresh', 'account', 'Check again', 'Comprobar de nuevo', ['refresh', 'providers', 'proveedores']),
  entry('language', 'language', 'App language', 'Idioma de la app', ['english', 'spanish', 'inglés', 'español']),
  entry('notifications-mode', 'notifications', 'When to notify', 'Cuándo avisar', ['mode', 'off', 'unfocused', 'modo', 'apagado']),
  entry('notifications-try', 'notifications', 'Try it', 'Probar', ['test', 'toast', 'probar', 'aviso']),
  entry('sound-reply', 'notifications', 'Reply sound', 'Sonido de respuesta', ['sound', 'tone', 'sonido', 'tono']),
  entry('sound-needs-you', 'notifications', 'Needs-you sound', 'Sonido de atención', ['sound', 'tone', 'sonido', 'tono']),
  entry('sound-failure', 'notifications', 'Failure sound', 'Sonido de fallo', ['sound', 'error', 'tone', 'sonido', 'tono']),
  entry('phone-switch', 'phone', 'Phone access', 'Acceso desde el celular', ['tailscale', 'switch', 'interruptor', 'remote', 'remoto']),
  entry('phone-rotate', 'phone', 'Rotate address', 'Rotar dirección', ['rotate', 'address', 'rotar', 'dirección']),
  entry('general-recheck', 'general', 'Check again', 'Comprobar de nuevo', ['environment', 'tools', 'entorno', 'herramientas']),
  entry('data-open', 'data', 'Open config folder', 'Abrir carpeta de configuración', ['folder', 'config', 'carpeta', 'configuración']),
  entry('data-export', 'data', 'Export settings', 'Exportar ajustes', ['backup', 'json', 'respaldo']),
  entry('data-import', 'data', 'Import settings', 'Importar ajustes', ['backup', 'json', 'restore', 'respaldo', 'restaurar']),
  entry('data-clear', 'data', 'Clear caches and drafts', 'Limpiar cachés y borradores', ['cache', 'drafts', 'clear', 'caché', 'borradores', 'limpiar']),
]

/** The control's own name in `language`. */
export function controlLabel(entry: ControlEntry, language: LanguageView): string {
  return language === 'es' ? entry.es : entry.en
}

/** One result's line: its section, then its control ("Notifications › Try it"). */
export function controlResultLabel(
  entry: ControlEntry,
  titles: Record<Section, string>,
  language: LanguageView,
): string {
  return `${titles[entry.section]} › ${controlLabel(entry, language)}`
}

/** Everything one control can be found by, folded. */
function haystack(entry: ControlEntry, titles: Record<Section, string>): string {
  return fold([entry.en, entry.es, titles[entry.section], ...(entry.keywords ?? [])].join(' '))
}

/** The words a query asks for, folded: an empty query asks for nothing. */
function terms(query: string): string[] {
  return fold(query).split(/\s+/).filter((term) => term !== '')
}

/**
 * The controls `query` reaches, in index order. An empty query reaches nothing -
 * the control rows only appear once the user types, so the empty field still
 * draws the rail exactly as it always was.
 */
export function matchingControls(query: string, titles: Record<Section, string>): ControlEntry[] {
  const asked = terms(query)
  if (asked.length === 0) return []
  return CONTROL_INDEX.filter((candidate) => {
    const text = haystack(candidate, titles)
    return asked.every((term) => text.includes(term))
  })
}

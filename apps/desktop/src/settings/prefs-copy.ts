// The words of the three settings-improvements panes (T2), in both languages:
// Terminal, Files and editor, and Data and backup. One dictionary per language
// and one builder each, so a pane redraws in the same tick the language changes.
import type {
  LanguageView,
  MarkdownModeView,
  TerminalCursorStyleView,
  TerminalRightClickView,
  TerminalShellView,
} from '../contract/bindings'

/** The Terminal pane's own words. */
export interface TerminalPrefsCopy {
  shellGroup: string
  shells: Record<TerminalShellView, string>
  fontGroup: string
  decrease: string
  increase: string
  scrollbackGroup: string
  scrollbackOption: (lines: number) => string
  cursorBlink: string
  cursorGroup: string
  cursorStyles: Record<TerminalCursorStyleView, string>
  rightClickGroup: string
  rightClick: Record<TerminalRightClickView, string>
  reset: string
  resetNote: string
}

/** The Files and editor pane's own words. */
export interface FilesPrefsCopy {
  markdownGroup: string
  markdownViews: Record<MarkdownModeView, string>
  fontGroup: string
  decrease: string
  increase: string
  tabGroup: string
  tabOption: (size: number) => string
  wrapGroup: string
  wrapOn: string
  wrapOff: string
  highlightGroup: string
  highlightOption: (kb: number) => string
  highlightNote: string
  reset: string
  resetNote: string
}

/** The Data and backup pane's own words. */
export interface DataCopy {
  configGroup: string
  configUnknown: string
  openFolder: string
  openSuccess: string
  openFailed: (reason: string) => string
  backupGroup: string
  export: string
  exportNote: string
  exportSuccess: string
  exportFailed: (reason: string) => string
  import: string
  importNote: string
  importSuccess: string
  importFailed: (reason: string) => string
  localGroup: string
  drafts: (count: number, chars: number) => string
  cache: (entries: number, chars: number) => string
  diagrams: (entries: number) => string
  clear: string
  clearWarn: string
  clearConfirm: string
  clearCancel: string
  cleared: string
}

const TERMINAL_EN: TerminalPrefsCopy = {
  shellGroup: 'Default shell',
  shells: {
    auto: 'Auto',
    pwsh: 'PowerShell 7',
    'windows-powershell': 'Windows PowerShell',
    cmd: 'cmd',
    'git-bash': 'Git Bash',
  },
  fontGroup: 'Font size',
  decrease: 'Decrease font size',
  increase: 'Increase font size',
  scrollbackGroup: 'Scrollback',
  scrollbackOption: (lines) => `${lines} lines`,
  cursorBlink: 'Blinking cursor',
  cursorGroup: 'Cursor style',
  cursorStyles: { block: 'Block', underline: 'Underline', bar: 'Bar' },
  rightClickGroup: 'Right-click behavior',
  rightClick: { smart: 'Smart', paste: 'Paste', copy: 'Copy' },
  reset: 'Reset section',
  resetNote: 'New tabs use these preferences. Tabs already open keep their shell.',
}

const TERMINAL_ES: TerminalPrefsCopy = {
  shellGroup: 'Shell predeterminado',
  shells: {
    auto: 'Automático',
    pwsh: 'PowerShell 7',
    'windows-powershell': 'Windows PowerShell',
    cmd: 'cmd',
    'git-bash': 'Git Bash',
  },
  fontGroup: 'Tamaño de letra',
  decrease: 'Reducir el tamaño de letra',
  increase: 'Aumentar el tamaño de letra',
  scrollbackGroup: 'Desplazamiento',
  scrollbackOption: (lines) => `${lines} líneas`,
  cursorBlink: 'Cursor parpadeante',
  cursorGroup: 'Estilo del cursor',
  cursorStyles: { block: 'Bloque', underline: 'Subrayado', bar: 'Barra' },
  rightClickGroup: 'Comportamiento del clic derecho',
  rightClick: { smart: 'Inteligente', paste: 'Pegar', copy: 'Copiar' },
  reset: 'Restablecer sección',
  resetNote: 'Las pestañas nuevas usan estas preferencias. Las que ya están abiertas conservan su shell.',
}

const FILES_EN: FilesPrefsCopy = {
  markdownGroup: 'Default markdown view',
  markdownViews: { preview: 'Preview', split: 'Split', edit: 'Edit' },
  fontGroup: 'Editor font size',
  decrease: 'Decrease font size',
  increase: 'Increase font size',
  tabGroup: 'Tab size',
  tabOption: (size) => `${size} spaces`,
  wrapGroup: 'Word wrap',
  wrapOn: 'On',
  wrapOff: 'Off',
  highlightGroup: 'Large-file highlight limit',
  highlightOption: (kb) => `${kb} KB`,
  highlightNote: 'Files larger than this open without syntax colors.',
  reset: 'Reset section',
  resetNote: 'Applies to files opened from now on; open tabs keep their own view.',
}

const FILES_ES: FilesPrefsCopy = {
  markdownGroup: 'Vista de markdown predeterminada',
  markdownViews: { preview: 'Vista', split: 'Dividida', edit: 'Editar' },
  fontGroup: 'Tamaño de letra del editor',
  decrease: 'Reducir el tamaño de letra',
  increase: 'Aumentar el tamaño de letra',
  tabGroup: 'Tamaño de tabulación',
  tabOption: (size) => `${size} espacios`,
  wrapGroup: 'Ajuste de línea',
  wrapOn: 'Activado',
  wrapOff: 'Desactivado',
  highlightGroup: 'Umbral de resaltado para archivos grandes',
  highlightOption: (kb) => `${kb} KB`,
  highlightNote: 'Los archivos más grandes que esto se abren sin colores de sintaxis.',
  reset: 'Restablecer sección',
  resetNote: 'Se aplica a los archivos que se abran desde ahora; las pestañas abiertas conservan su vista.',
}

const DATA_EN: DataCopy = {
  configGroup: 'Config folder',
  configUnknown: 'This run has not resolved a config folder.',
  openFolder: 'Open config folder',
  openSuccess: 'Opened the config folder.',
  openFailed: (reason) => `Could not open the config folder: ${reason}`,
  backupGroup: 'Backup',
  export: 'Export settings',
  exportNote: 'Downloads a JSON file with your non-secret preferences.',
  exportSuccess: 'Settings exported.',
  exportFailed: (reason) => `Could not export settings: ${reason}`,
  import: 'Import settings',
  importNote: 'Replaces your non-secret preferences from a JSON file. Credentials, account and phone secrets are never imported.',
  importSuccess: 'Settings imported.',
  importFailed: (reason) => `Could not import settings: ${reason}`,
  localGroup: 'Local data',
  drafts: (count, chars) => `${count} draft${count === 1 ? '' : 's'} · ${chars.toLocaleString('en')} chars`,
  cache: (entries, chars) => `${entries} cached file${entries === 1 ? '' : 's'} · ${chars.toLocaleString('en')} chars`,
  diagrams: (entries) => `${entries} cached diagram${entries === 1 ? '' : 's'}`,
  clear: 'Clear caches and drafts',
  clearWarn: 'This discards every unsaved draft and clears the file and diagram caches. This cannot be undone.',
  clearConfirm: 'Clear anyway',
  clearCancel: 'Keep them',
  cleared: 'Caches and drafts cleared.',
}

const DATA_ES: DataCopy = {
  configGroup: 'Carpeta de configuración',
  configUnknown: 'Esta ejecución no resolvió una carpeta de configuración.',
  openFolder: 'Abrir carpeta de configuración',
  openSuccess: 'Se abrió la carpeta de configuración.',
  openFailed: (reason) => `No se pudo abrir la carpeta de configuración: ${reason}`,
  backupGroup: 'Respaldo',
  export: 'Exportar ajustes',
  exportNote: 'Descarga un archivo JSON con tus preferencias no secretas.',
  exportSuccess: 'Ajustes exportados.',
  exportFailed: (reason) => `No se pudieron exportar los ajustes: ${reason}`,
  import: 'Importar ajustes',
  importNote: 'Reemplaza tus preferencias no secretas desde un archivo JSON. Las credenciales, la cuenta y los secretos del celular nunca se importan.',
  importSuccess: 'Ajustes importados.',
  importFailed: (reason) => `No se pudieron importar los ajustes: ${reason}`,
  localGroup: 'Datos locales',
  drafts: (count, chars) => `${count} borrador${count === 1 ? '' : 'es'} · ${chars.toLocaleString('es')} caracteres`,
  cache: (entries, chars) => `${entries} archivo${entries === 1 ? '' : 's'} en caché · ${chars.toLocaleString('es')} caracteres`,
  diagrams: (entries) => `${entries} diagrama${entries === 1 ? '' : 's'} en caché`,
  clear: 'Limpiar cachés y borradores',
  clearWarn: 'Esto descarta todos los borradores sin guardar y limpia las cachés de archivos y diagramas. No se puede deshacer.',
  clearConfirm: 'Limpiar de todos modos',
  clearCancel: 'Conservarlos',
  cleared: 'Cachés y borradores limpiados.',
}

export function terminalPrefsCopy(language: LanguageView): TerminalPrefsCopy { return language === 'es' ? TERMINAL_ES : TERMINAL_EN }
export function filesPrefsCopy(language: LanguageView): FilesPrefsCopy { return language === 'es' ? FILES_ES : FILES_EN }
export function dataCopy(language: LanguageView): DataCopy { return language === 'es' ? DATA_ES : DATA_EN }

// The Files tab words (pwa-parity S10): the tab's own label, the list states,
// the search and match count, the viewer notes and the failures of the three
// reads, in both languages the app writes in.
import type { LanguageView } from '../../../src/phone/contract'
import type { ReadFailure } from '../read'

export interface FilesCopy {
  /** The tab label and the list's accessible name. */
  files: string
  loading: string
  retry: string
  noWorkspace: string
  empty: string
  truncated: string
  searchLabel: string
  count: (shown: number, total: number) => string
  noMatches: string
  backToFiles: string
  binary: string
  fileTruncated: string
  fileLoading: string
  treeErrors: Record<ReadFailure, string>
  fileErrors: Record<ReadFailure, string>
  modeLabel: string
  modeFiles: string
  modeCode: string
  codeSearchPlaceholder: string
  codeSearchIdle: string
  codeSearching: string
  codeNoResults: string
  codeFailed: string
  codeBusy: string
  codeCount: (count: number) => string
  codeTruncated: (count: number) => string
  codeResultLine: (line: number, column: number) => string
  codeOpenResult: (path: string, line: number) => string
}

const ENGLISH: FilesCopy = {
  files: 'Files',
  loading: 'Loading files…',
  retry: 'Retry',
  noWorkspace: 'This chat has no folder yet.',
  empty: 'This folder has no files.',
  truncated: 'This folder has more files than can be listed here.',
  searchLabel: 'Search files…',
  count: (shown, total) =>
    shown === total
      ? `${total} ${total === 1 ? 'file' : 'files'}`
      : `${shown} of ${total} files`,
  noMatches: 'No files match that search.',
  backToFiles: 'Back to files',
  binary: 'This file is not shown as text.',
  fileTruncated: 'Only the beginning of the file is shown.',
  fileLoading: 'Loading file…',
  treeErrors: {
    network: 'Could not reach the computer. Check the connection.',
    missing: 'That folder is no longer on the computer.',
    refused: 'The computer did not list that folder.',
  },
  fileErrors: {
    network: 'Could not reach the computer. Check the connection.',
    missing: 'That file is no longer in this folder.',
    refused: 'The computer did not show that file.',
  },
  modeLabel: 'Files view',
  modeFiles: 'Files',
  modeCode: 'Code',
  codeSearchPlaceholder: 'Search code…',
  codeSearchIdle: 'Type a term to search inside this folder.',
  codeSearching: 'Searching…',
  codeNoResults: 'No matches in this folder.',
  codeFailed: 'Could not search this folder.',
  codeBusy: 'The computer is busy searching. Try again in a moment.',
  codeCount: (count) => (count === 1 ? '1 match' : `${count} matches`),
  codeTruncated: (count) => `Showing the first ${count} matches.`,
  codeResultLine: (line, column) => `L${line}:${column}`,
  codeOpenResult: (path, line) => `Open ${path} at line ${line}`,
}

const SPANISH: typeof ENGLISH = {
  files: 'Archivos',
  loading: 'Cargando archivos…',
  retry: 'Reintentar',
  noWorkspace: 'Este chat todavía no tiene carpeta.',
  empty: 'Esta carpeta no tiene archivos.',
  truncated: 'Esta carpeta tiene más archivos de los que se pueden listar aquí.',
  searchLabel: 'Buscar archivos…',
  count: (shown, total) =>
    shown === total
      ? `${total} ${total === 1 ? 'archivo' : 'archivos'}`
      : `${shown} de ${total} archivos`,
  noMatches: 'Ningún archivo coincide con esa búsqueda.',
  backToFiles: 'Volver a los archivos',
  binary: 'Este archivo no se muestra como texto.',
  fileTruncated: 'Solo se muestra el comienzo del archivo.',
  fileLoading: 'Cargando archivo…',
  treeErrors: {
    network: 'No se pudo conectar con la computadora. Revisá la conexión.',
    missing: 'Esa carpeta ya no existe en la computadora.',
    refused: 'La computadora no listó esa carpeta.',
  },
  fileErrors: {
    network: 'No se pudo conectar con la computadora. Revisá la conexión.',
    missing: 'Ese archivo ya no está en esta carpeta.',
    refused: 'La computadora no mostró ese archivo.',
  },
  modeLabel: 'Vista de archivos',
  modeFiles: 'Archivos',
  modeCode: 'Código',
  codeSearchPlaceholder: 'Buscar en el código…',
  codeSearchIdle: 'Escribí un término para buscar en esta carpeta.',
  codeSearching: 'Buscando…',
  codeNoResults: 'No hay coincidencias en esta carpeta.',
  codeFailed: 'No se pudo buscar en esta carpeta.',
  codeBusy: 'La computadora está ocupada buscando. Probá de nuevo en un momento.',
  codeCount: (count) => (count === 1 ? '1 coincidencia' : `${count} coincidencias`),
  codeTruncated: (count) => `Se muestran las primeras ${count} coincidencias.`,
  codeResultLine: (line, column) => `L${line}:${column}`,
  codeOpenResult: (path, line) => `Abrir ${path} en la línea ${line}`,
}

/** The Files tab's words in `language`, the whole dictionary at once. */
export function filesCopy(language: LanguageView): FilesCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

// The Cambios explorer's and file preview's own words (changes-tree-viewer
// T2/T3), in both languages the app speaks.
import type { LanguageView } from '../contract/bindings'

export interface TreeCopy {
  searchPlaceholder: string
  refreshTree: string
  collapseAllTree: string
  loadingTree: string
  noFolder: string
  noFiles: string
  noMatches: string
  treeFailed: string
  treeTruncated: (limit: number) => string
  branchLabel: string
  changesTotals: (added: number, deleted: number) => string
  filesChanged: (count: number) => string
  filePreview: string
  closeFile: string
  loadingFile: string
  fileFailed: string
  binaryFile: string
  truncatedFile: string
  expandFolder: (name: string) => string
  collapseFolder: (name: string) => string
  openFile: (name: string) => string
  zoomIn: string
  zoomOut: string
  zoomReset: string
  modeGroup: string
  previewMode: string
  editMode: string
  splitMode: string
  editingFile: (name: string) => string
  saveFile: string
  discardChanges: string
  savingFile: string
  savedFile: string
  unsavedChanges: string
  saveFailed: string
  officeLoading: string
  officeFailed: string
  officeUnsupported: string
  officeTruncated: string
  officeEmpty: string
  openExternally: string
}

const ENGLISH: TreeCopy = {
  searchPlaceholder: 'Search files...',
  refreshTree: 'Refresh files',
  collapseAllTree: 'Collapse all folders',
  loadingTree: 'Reading files...',
  noFolder: 'This chat has no folder yet',
  noFiles: 'No files in this folder',
  noMatches: 'No files match',
  treeFailed: 'Could not read this folder',
  treeTruncated: (limit) => `Showing the first ${limit} files`,
  branchLabel: 'Current branch',
  changesTotals: (added, deleted) => `+${added} -${deleted} lines changed`,
  filesChanged: (count) => (count === 1 ? '1 file changed' : `${count} files changed`),
  filePreview: 'File preview',
  closeFile: 'Close file',
  loadingFile: 'Reading file...',
  fileFailed: 'Could not open this file',
  binaryFile: 'This file is binary and cannot be shown as text.',
  truncatedFile: 'Showing the first 512 KB of this file.',
  expandFolder: (name) => `Expand ${name}`,
  collapseFolder: (name) => `Collapse ${name}`,
  openFile: (name) => `Open ${name} in the panel`,
  zoomIn: 'Zoom in',
  zoomOut: 'Zoom out',
  zoomReset: 'Reset zoom',
  modeGroup: 'File view mode',
  previewMode: 'Preview',
  editMode: 'Edit',
  splitMode: 'Split',
  editingFile: (name) => `Editing ${name}`,
  saveFile: 'Save',
  discardChanges: 'Discard',
  savingFile: 'Saving...',
  savedFile: 'Saved',
  unsavedChanges: 'Unsaved changes',
  saveFailed: 'Could not save this file',
  officeLoading: 'Reading document...',
  officeFailed: 'Could not preview this document',
  officeUnsupported: 'Preview is not available for this format.',
  officeTruncated: 'Showing part of this document.',
  officeEmpty: 'This document has no content.',
  openExternally: 'Open with system app',
}

const SPANISH: TreeCopy = {
  searchPlaceholder: 'Buscar archivos...',
  refreshTree: 'Actualizar archivos',
  collapseAllTree: 'Contraer todas las carpetas',
  loadingTree: 'Leyendo archivos...',
  noFolder: 'Este chat todavía no tiene carpeta',
  noFiles: 'No hay archivos en esta carpeta',
  noMatches: 'No hay archivos que coincidan',
  treeFailed: 'No se pudo leer esta carpeta',
  treeTruncated: (limit) => `Se muestran los primeros ${limit} archivos`,
  branchLabel: 'Rama actual',
  changesTotals: (added, deleted) => `+${added} -${deleted} líneas cambiadas`,
  filesChanged: (count) => (count === 1 ? '1 archivo cambiado' : `${count} archivos cambiados`),
  filePreview: 'Vista del archivo',
  closeFile: 'Cerrar archivo',
  loadingFile: 'Leyendo archivo...',
  fileFailed: 'No se pudo abrir este archivo',
  binaryFile: 'Este archivo es binario y no se puede mostrar como texto.',
  truncatedFile: 'Se muestra el primer 512 KB de este archivo.',
  expandFolder: (name) => `Expandir ${name}`,
  collapseFolder: (name) => `Contraer ${name}`,
  openFile: (name) => `Abrir ${name} en el panel`,
  zoomIn: 'Acercar',
  zoomOut: 'Alejar',
  zoomReset: 'Restablecer zoom',
  modeGroup: 'Modo de vista del archivo',
  previewMode: 'Vista',
  editMode: 'Editar',
  splitMode: 'Dividido',
  editingFile: (name) => `Editando ${name}`,
  saveFile: 'Guardar',
  discardChanges: 'Descartar',
  savingFile: 'Guardando...',
  savedFile: 'Guardado',
  unsavedChanges: 'Cambios sin guardar',
  saveFailed: 'No se pudo guardar este archivo',
  officeLoading: 'Leyendo documento...',
  officeFailed: 'No se pudo previsualizar este documento',
  officeUnsupported: 'Vista previa no disponible para este formato.',
  officeTruncated: 'Se muestra una parte de este documento.',
  officeEmpty: 'Este documento no tiene contenido.',
  openExternally: 'Abrir con la app del sistema',
}

export function treeCopy(language: LanguageView): TreeCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

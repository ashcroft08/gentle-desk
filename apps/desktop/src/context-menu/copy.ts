import type { LanguageView } from '../contract/bindings'

export type MenuActionId = 'cut' | 'copy' | 'paste' | 'selectAll' | 'copyLink'

/** The custom context menu's words, one dictionary per language. */
export type ContextMenuCopy = Record<MenuActionId, string>

const ENGLISH: ContextMenuCopy = {
  cut: 'Cut',
  copy: 'Copy',
  paste: 'Paste',
  selectAll: 'Select all',
  copyLink: 'Copy link',
}

const SPANISH: ContextMenuCopy = {
  cut: 'Cortar',
  copy: 'Copiar',
  paste: 'Pegar',
  selectAll: 'Seleccionar todo',
  copyLink: 'Copiar vínculo',
}

export function contextMenuCopy(language: LanguageView): ContextMenuCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

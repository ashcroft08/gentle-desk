import { describe, expect, it } from 'vitest'
import { paletteCopy } from './copy'

describe('the palette copy', () => {
  it('draws the English words', () => {
    const copy = paletteCopy('en')
    expect(copy.title).toBe('Command palette')
    expect(copy.quickOpenTitle).toBe('Quick open')
    expect(copy.placeholderAll).toBe('Search chats, workspaces, files, and actions…')
    expect(copy.placeholderFiles('one')).toBe('Search files in one…')
    expect(copy.placeholderFiles('')).toBe('Search workspace files…')
    expect(copy.groups).toEqual({
      chat: 'Chats',
      workspace: 'Workspaces',
      file: 'Files',
      action: 'Actions',
    })
    expect(copy.loading).toBe('Loading…')
    expect(copy.noResults('zzz')).toBe('No results for “zzz”')
    expect(copy.emptyTitle).toBe('Nothing to show yet')
    expect(copy.newChat).toBe('New chat')
    expect(copy.settings).toBe('Open Settings')
    expect(copy.toggleTheme).toBe('Toggle theme')
    expect(copy.language('English')).toBe('Language: English')
    expect(copy.language('Español')).toBe('Language: Español')
  })

  it('draws neutral Spanish for the same shape', () => {
    const copy = paletteCopy('es')
    expect(copy.title).toBe('Paleta de comandos')
    expect(copy.quickOpenTitle).toBe('Apertura rápida')
    expect(copy.placeholderAll).toBe('Busca chats, espacios de trabajo, archivos y acciones…')
    expect(copy.placeholderFiles('uno')).toBe('Busca archivos en uno…')
    expect(copy.placeholderFiles('')).toBe('Busca archivos del espacio de trabajo…')
    expect(copy.groups).toEqual({
      chat: 'Chats',
      workspace: 'Espacios de trabajo',
      file: 'Archivos',
      action: 'Acciones',
    })
    expect(copy.loading).toBe('Cargando…')
    expect(copy.noResults('zzz')).toBe('Sin resultados para «zzz»')
    expect(copy.newChat).toBe('Chat nuevo')
    expect(copy.settings).toBe('Abrir Ajustes')
    expect(copy.toggleTheme).toBe('Cambiar tema')
    expect(copy.language('English')).toBe('Idioma: English')
    expect(copy.language('Español')).toBe('Idioma: Español')
  })

  it('translates every word: nothing of the palette is left in English', () => {
    const english = paletteCopy('en')
    const spanish = paletteCopy('es')
    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const key of Object.keys(english) as (keyof typeof english)[]) {
      if (key === 'groups') continue
      if (typeof english[key] === 'string') {
        expect(spanish[key], key).not.toBe(english[key])
      }
    }
    expect(spanish.groups.action).not.toBe(english.groups.action)
    expect(spanish.groups.workspace).not.toBe(english.groups.workspace)
    expect(spanish.groups.file).not.toBe(english.groups.file)
    expect(spanish.noResults('chat')).not.toBe(english.noResults('chat'))
    expect(spanish.placeholderFiles('one')).not.toBe(english.placeholderFiles('one'))
    expect(spanish.themeDetail('Dark')).not.toBe(english.themeDetail('Dark'))
    expect(spanish.language('English')).not.toBe(english.language('English'))
  })
})

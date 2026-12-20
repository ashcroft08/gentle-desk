import { describe, expect, it } from 'vitest'
import { fileCopy } from './file-copy'

describe('the file drawer copy', () => {
  it('speaks English and Spanish with the same shape', () => {
    const en = fileCopy('en')
    const es = fileCopy('es')
    expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort())
    expect(en.tabsLabel).toBe('Open files')
    expect(es.tabsLabel).toBe('Archivos abiertos')
    expect(en.copyPath).toBe('Copy path')
    expect(es.copyPath).toBe('Copiar ruta')
    expect(en.closeTab('app.ts')).toBe('Close app.ts tab')
    expect(es.closeTab('app.ts')).toBe('Cerrar pestaña app.ts')
    expect(en.findPlaceholder).toBe('Find in file...')
    expect(es.findPlaceholder).toBe('Buscar en el archivo...')
    expect(en.noMatches).toBe('No matches')
    expect(es.noMatches).toBe('Sin coincidencias')
    expect(en.matchCount(1, 3)).toBe('1 of 3')
    expect(es.matchCount(1, 3)).toBe('1 de 3')
    expect(es.findNext).not.toBe(en.findNext)
    expect(es.findPrevious).not.toBe(en.findPrevious)
    expect(es.closeFind).not.toBe(en.closeFind)
  })
})

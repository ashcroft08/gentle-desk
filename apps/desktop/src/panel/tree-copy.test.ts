import { describe, expect, it } from 'vitest'
import { treeCopy } from './tree-copy'

describe('the Cambios explorer copy', () => {
  it('speaks English and Spanish with the same shape', () => {
    const en = treeCopy('en')
    const es = treeCopy('es')
    expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort())
    expect(es.searchPlaceholder).toBe('Buscar archivos...')
    expect(en.searchPlaceholder).toBe('Search files...')
    expect(es.changesTotals(12, 44)).toBe('+12 -44 líneas cambiadas')
    expect(en.changesTotals(12, 44)).toBe('+12 -44 lines changed')
    expect(es.filesChanged(1)).toBe('1 archivo cambiado')
    expect(en.filesChanged(1)).toBe('1 file changed')
    expect(es.treeFailed).not.toBe(en.treeFailed)
  })
})

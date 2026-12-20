// The three panes' words (settings-improvements T2), in both languages: the same
// shape in each column and nothing left in English.
import { describe, expect, it } from 'vitest'
import { dataCopy, filesPrefsCopy, terminalPrefsCopy } from './prefs-copy'

describe('the preference panes copy', () => {
  it('draws the Terminal pane in both languages, same shape', () => {
    const en = terminalPrefsCopy('en')
    const es = terminalPrefsCopy('es')

    expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort())
    expect(en.shells.auto).toBe('Auto')
    expect(es.shells.auto).toBe('Automático')
    expect(en.cursorStyles).toEqual({ block: 'Block', underline: 'Underline', bar: 'Bar' })
    expect(es.rightClick.smart).toBe('Inteligente')
    expect(en.scrollbackOption(1000)).toBe('1000 lines')
    expect(es.scrollbackOption(1000)).toBe('1000 líneas')
  })

  it('draws the Files and editor pane in both languages, same shape', () => {
    const en = filesPrefsCopy('en')
    const es = filesPrefsCopy('es')

    expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort())
    expect(en.markdownViews).toEqual({ preview: 'Preview', split: 'Split', edit: 'Edit' })
    expect(es.markdownViews).toEqual({ preview: 'Vista', split: 'Dividida', edit: 'Editar' })
    expect(en.tabOption(4)).toBe('4 spaces')
    expect(es.tabOption(4)).toBe('4 espacios')
    expect(en.highlightOption(200)).toBe('200 KB')
  })

  it('draws the Data and backup pane in both languages, same shape', () => {
    const en = dataCopy('en')
    const es = dataCopy('es')

    expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort())
    expect(en.export).toBe('Export settings')
    expect(es.export).toBe('Exportar ajustes')
    // One draft is singular, several are plural.
    expect(en.drafts(1, 20)).toBe('1 draft · 20 chars')
    expect(en.drafts(3, 20)).toBe('3 drafts · 20 chars')
    expect(en.clearWarn).toContain('unsaved draft')
  })
})

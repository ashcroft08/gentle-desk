import { describe, expect, it } from 'vitest'
import APP_ENTRY from '../app.css?raw'
import { APP_CSS, SHEETS } from './sheet'

/** Most raw lines one area sheet may hold (css-split T1): a sheet that grows
 * past this is a new area, not a reason to inflate the file again. */
const MAX_SHEET_LINES = 1100

describe('the desktop stylesheet split', () => {
  it('keeps app.css as the ordered @import entry only', () => {
    const lines = APP_ENTRY.replace(/\/\*[\s\S]*?\*\//g, '')
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter((line) => line !== '')
    expect(lines[0]).toBe("@import './theme.css';")
    expect(lines.slice(1)).toEqual(SHEETS.map(([name]) => `@import './styles/${name}';`))
  })

  it('gives every area sheet real rules and keeps each under the line budget', () => {
    for (const [name, css] of SHEETS) {
      expect(css.trim(), name).not.toBe('')
      expect(css.split('\n').length, name).toBeLessThanOrEqual(MAX_SHEET_LINES)
    }
    expect(APP_CSS).toBe(SHEETS.map(([, css]) => css).join('\n'))
  })
})

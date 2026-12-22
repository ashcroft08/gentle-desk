// The file preview header at a narrow drawer (narrow-width S1): its toolbar
// buttons ("Copiar ruta", "Abrir con la app del sistema", "Vista/Editar", close)
// are non-shrinking, so with a fixed-height, non-wrapping header the actions
// overflowed and disappeared when the lateral drawer narrowed. The header now
// wraps onto a second line and keeps a title floor while the buttons keep their
// size. jsdom lays nothing out, so the rules are pinned as TEXT.

import { describe, expect, it } from 'vitest'
import { APP_CSS } from '../styles/sheet'

/** The body of the rule whose selector is `selector`, in `sheet`. */
function ruleIn(sheet: string, selector: string): string {
  const pattern = selector
    .trim()
    .replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    .replace(/\s+/g, '\\s+')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${pattern}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

/** The body of the rule whose selector is `selector`, in the app sheet. */
function rule(selector: string): string {
  return ruleIn(APP_CSS, selector)
}

describe('the file preview header keeps its buttons visible at any width', () => {
  it('wraps the header instead of clipping its actions and keeps the row height as a minimum', () => {
    const head = rule('.fd-head')

    expect(head).toContain('flex-wrap: wrap')
    expect(head).toContain('min-height: var(--chrome-row-h)')
    expect(head).not.toMatch(/(^|[;\s])height:\s*var\(--chrome-row-h\)/)
  })

  it('gives the title a floor so the actions wrap before the title collapses', () => {
    const title = rule('.fd-title')

    expect(title).toContain('min-width: 64px')
    expect(title).toContain('text-overflow: ellipsis')
  })

  it('keeps every toolbar control non-shrinking', () => {
    expect(rule('.fd-actions')).toContain('flex: none')
    expect(rule('.fd-open')).toContain('flex: none')
    expect(rule('.fd-close')).toContain('flex: none')
    expect(rule('.fd-mode')).toContain('flex: none')
  })
})

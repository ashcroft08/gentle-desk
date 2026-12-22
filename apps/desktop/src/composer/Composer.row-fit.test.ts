// The composer row at a narrow pane: the maintainer's screenshot showed the
// model label ("DeepSeek V4.1 Flash (live)") painted over the folder and the
// context chip. The row is one unwrapped flex line; its groups carried
// `min-width: 0`, so they shrank below their nowrap content and the text
// overflowed its neighbours instead of truncating.
//
// The fix: only the two groups that name something long (the model chip and the
// folder) give up width, and their labels ellipsize. Every other group and
// control holds its size. jsdom lays nothing out, so the rules are pinned as
// TEXT, the way `Composer.dock.test.ts` pins its own.

import { describe, expect, it } from 'vitest'
import { APP_CSS } from '../styles/sheet'
import EFFORT_PICKER from './EffortPicker.svelte?raw'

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

describe('the composer row fits a narrow pane without overlap', () => {
  it('keeps the groups that are not long labels at their own size', () => {
    expect(rule('.composer .row .grp')).toContain('flex: none')
  })

  it('lets only the model chip and the folder group give up width', () => {
    const shrinking = rule('.composer .row .grp:has(> .chip), .composer .row .grp:has(> .folder)')

    expect(shrinking).toContain('flex: 0 1 auto')
  })

  it('truncates the model label with an ellipsis instead of spilling over its neighbours', () => {
    expect(rule('.pill-select')).toContain('min-width: 0')
    expect(rule('.pill')).toContain('min-width: 0')
    const value = rule('.pill-value')
    expect(value).toContain('overflow: hidden')
    expect(value).toContain('text-overflow: ellipsis')
  })

  it('keeps a readable floor on the model label so it never collapses to its glyph', () => {
    expect(rule('.pill-select .pill-value')).toContain('min-width: 48px')
  })

  it('truncates the folder name with an ellipsis inside its button', () => {
    const name = rule('.composer .row .folder .t')

    expect(name).toContain('min-width: 32px')
    expect(name).toContain('text-overflow: ellipsis')
  })

  it('wraps the row instead of hiding its controls when the pane is narrower than their floors', () => {
    const row = rule('.composer .row:hover')
    expect(row).toContain('flex-wrap: wrap')
    expect(row).toContain('row-gap: 6px')
  })

  it('keeps the effort label at its size beside the shrinking model value', () => {
    expect(ruleIn(EFFORT_PICKER, '.effort-select')).toContain('flex: none')
  })
})

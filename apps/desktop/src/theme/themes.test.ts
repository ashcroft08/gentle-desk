// The six theme names, checked against the two places that must agree with them:
// the stylesheet that paints them and the app's own rules. A drift here is a
// window that keeps its old colors after the user picks a theme, so the names
// are pinned as text instead of trusted. The stylesheets come in as `?raw`
// text, which Vitest turns into an EMPTY module unless `test.css.include` lists
// them (vitest.config.ts does): the first test below fails on an empty one, so
// an unlisted stylesheet cannot make the others pass silently. No Node module is
// imported here on purpose: svelte-check type-checks this file, and a clean
// checkout has no `@types/node` for it.
import { describe, expect, it } from 'vitest'
import THEME_CSS from '../theme.css?raw'
import { APP_CSS } from '../styles/sheet'
import type { ThemeView } from '../contract/bindings'
import { THEMES, themeLabelsCopy } from './themes'

/** The English labels, exactly as the picker drew them before 0.2.0. */
const ENGLISH: Record<ThemeView, string> = {
  system: 'System',
  dark: 'Dark',
  Gentle: 'Gentle',
  'Gentleman-Cute': 'Gentleman-Cute',
  'Gentleman-Sexy': 'Gentleman-Sexy',
  light: 'Light',
}

/** The Spanish labels: neutral Spanish, accents allowed. */
const SPANISH: Record<ThemeView, string> = {
  system: 'Sistema',
  dark: 'Oscuro',
  Gentle: 'Gentle',
  'Gentleman-Cute': 'Gentleman-Cute',
  'Gentleman-Sexy': 'Gentleman-Sexy',
  light: 'Claro',
}

/**
 * The three words that are NOT ours: a theme name is the identifier the config
 * stores, the contract carries and `theme.css` selects, so it is drawn as
 * itself in every language (D7).
 */
const SAME_IN_BOTH = new Set<ThemeView>(['Gentle', 'Gentleman-Cute', 'Gentleman-Sexy'])

/** The `[data-theme='<name>']` blocks a stylesheet declares. */
function dataThemeNames(css: string): string[] {
  const names = new Set<string>()
  for (const match of css.matchAll(/\[data-theme='([^']+)'\]/g)) names.add(match[1])
  return [...names]
}

/** One rule's body, by its exact selector, from a stylesheet. */
function ruleBody(css: string, selector: string): string {
  const start = css.indexOf(`${selector} {`)
  if (start < 0) throw new Error(`no rule for ${selector}`)
  const end = css.indexOf('}', start)
  return css.slice(start, end)
}

describe('the six theme names', () => {
  it('read the real stylesheets, never an empty module', () => {
    expect(THEME_CSS.length).toBeGreaterThan(500)
    expect(APP_CSS.length).toBeGreaterThan(500)
  })

  it('are the picker order the artboard draws', () => {
    expect(THEMES).toEqual([
      'system',
      'dark',
      'Gentle',
      'Gentleman-Cute',
      'Gentleman-Sexy',
      'light',
    ])
  })

  it('are the six data-theme blocks the stylesheet paints', () => {
    expect(dataThemeNames(THEME_CSS).sort()).toEqual([...THEMES].sort())
  })

  it('are the values the theme cards take their colors from', () => {
    // The cards are drawn on the page itself and each miniature carries its own
    // theme's `data-theme` attribute, so `theme.css`'s tokens color it: no fixed
    // palette, and nothing that could drift from the stylesheet.
    const shot = ruleBody(APP_CSS, '.tc-shot')
    expect(shot).toContain('background: var(--bg)')
    expect(shot).toContain('color: var(--text)')
    expect(ruleBody(APP_CSS, '.tc-prompt')).toContain('color: var(--accent)')
  })
})

describe('the theme labels', () => {
  it('draw the English labels the picker already drew', () => {
    expect(themeLabelsCopy('en')).toEqual(ENGLISH)
  })

  it('draw Spanish for the same six names', () => {
    expect(themeLabelsCopy('es')).toEqual(SPANISH)
  })

  it('label every theme, and translate every word that is ours', () => {
    const english = themeLabelsCopy('en')
    const spanish = themeLabelsCopy('es')

    // One label per theme, keyed by the identifier the picker carries.
    expect(Object.keys(english).sort()).toEqual([...THEMES].sort())
    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const theme of THEMES) {
      if (SAME_IN_BOTH.has(theme)) {
        // An identifier, drawn as itself in every language.
        expect(spanish[theme], theme).toBe(english[theme])
        continue
      }
      expect(spanish[theme], `the label of ${theme}`).not.toBe(english[theme])
    }
  })
})

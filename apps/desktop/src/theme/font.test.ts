// The page's typography (S1, S2, S4): the family and the base text size Rust
// owns, PAINTED on the page before the app mounts, so a window opened with a
// stored family and size never reflows after its first frame.
//
// What is pinned here is the pair of values the config's `css_stack()` and the
// approved artboard name, the ELEMENT each one lands on (the family on the root,
// the size on the body, which is what the stylesheet's one `font:` shorthand
// otherwise pins), and that the stylesheet's own base rule is left exactly as it
// was - the scaling reaches only what inherits from the body.
import '../test-support/dom-env'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { pushEvent, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import type { FontSizeView, FontView } from '../contract/bindings'
import { APP_CSS } from '../styles/sheet'
import { FONT_SIZES, FONT_SIZE_PX, FONTS, FONT_STACKS, paintFont, startFont } from './font'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The four stacks, quoted from `crates/runtime/src/app_config/font.rs`. */
const STACKS: Record<FontView, string> = {
  system: "-apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif",
  arial: "Arial, 'Helvetica Neue', Helvetica, sans-serif",
  verdana: 'Verdana, Geneva, Tahoma, sans-serif',
  georgia: "Georgia, 'Times New Roman', serif",
}

/** The four steps, over the 14px base this window has always been drawn at. */
const SIZES: Record<FontSizeView, string> = {
  '90': '12.6px',
  '100': '14px',
  '110': '15.4px',
  '125': '17.5px',
}

/** jsdom writes a family list back with double quotes: one stack, its quoting. */
function quoted(stack: string): string {
  return stack.replace(/'/g, '"')
}

/**
 * The stylesheet's `body` rule that draws the window's typography: the one with
 * the `font:` shorthand. `body` is named in two selector lists here (beside
 * `html`, and on its own), so the rule is found by what it DECLARES.
 */
function bodyRule(css: string): string {
  const rules = [...css.matchAll(/(?:^|[\r\n}])\s*body\s*\{([^}]*)\}/g)].map((match) =>
    match[1].replace(/\/\*[\s\S]*?\*\//g, ''),
  )
  const rule = rules.find((declarations) => /(^|\s)font:/.test(declarations))
  if (rule === undefined) throw new Error('the stylesheet has no body rule with a font shorthand')
  return rule
}

beforeEach(() => {
  resetTauriMock()
  document.documentElement.removeAttribute('style')
  document.body.removeAttribute('style')
})

describe('the page typography', () => {
  it('paints each of the four families at its own exact stack', () => {
    expect(FONTS).toEqual(['system', 'arial', 'verdana', 'georgia'])
    expect(FONT_STACKS).toEqual(STACKS)

    for (const font of FONTS) {
      paintFont(font, '100')

      expect(document.documentElement.style.fontFamily, font).toBe(quoted(STACKS[font]))
      // The body carries it too: the stylesheet's `font:` shorthand names its own
      // family, so the root's value alone would never reach the UI.
      expect(document.body.style.fontFamily, font).toBe(quoted(STACKS[font]))
    }
  })

  it('paints each of the four steps at its own pixels, on the body', () => {
    expect(FONT_SIZES).toEqual(['90', '100', '110', '125'])
    expect(FONT_SIZE_PX).toEqual(SIZES)

    for (const size of FONT_SIZES) {
      paintFont('system', size)

      expect(document.body.style.fontSize, size).toBe(SIZES[size])
    }
  })

  // The promise of the feature (S5): the sizes are applied on TOP of today's
  // stylesheet, never by rewriting it - the base stays 14px/1.5 and the explicit
  // pixel sizes of the rest of `app.css` are untouched by the choice.
  it('leaves the stylesheet body rule exactly as it was', () => {
    const rule = bodyRule(APP_CSS).replace(/\s+/g, ' ').trim()
    const font = /font:\s*([^;]+);/.exec(rule)?.[1]

    expect(font).toBe(`14px/1.5 ${STACKS.system}`)
    // No custom property either: the paint is an inline style, so a stylesheet
    // read as text still says which base the app is designed at.
    expect(rule).not.toMatch(/var\(--(ui-)?(font|size)/)
  })

  it('paints the stored choice from the first read, before anything is drawn', async () => {
    setHandler('get_view_state', () => viewState({ font: 'georgia', font_size: '125' }))

    await startFont()

    expect(document.documentElement.style.fontFamily).toBe(quoted(STACKS.georgia))
    expect(document.body.style.fontSize).toBe('17.5px')
  })

  it('paints every pushed family and size', async () => {
    setHandler('get_view_state', () => viewState({ font: 'system', font_size: '100' }))
    await startFont()

    pushEvent('state-changed', viewState({ font: 'verdana', font_size: '110' }))

    expect(document.documentElement.style.fontFamily).toBe(quoted(STACKS.verdana))
    expect(document.body.style.fontSize).toBe('15.4px')
  })

  it('keeps the defaults when the first read fails', async () => {
    // No handler for `get_view_state`: the command rejects, as a bridge that
    // could not answer does.
    await startFont()

    expect(document.documentElement.style.fontFamily).toBe(quoted(STACKS.system))
    expect(document.body.style.fontSize).toBe('14px')
  })

  it('stores nothing of its own: no copy survives a restart', async () => {
    setHandler('get_view_state', () => viewState({ font: 'arial' }))

    // The spy sits on jsdom's own `Storage`: the runner's global `localStorage`
    // differs between Node versions, so the test never reads that global.
    const write = vi.spyOn(window.Storage.prototype, 'setItem')

    await startFont()

    expect(write).not.toHaveBeenCalled()
    write.mockRestore()
  })
})

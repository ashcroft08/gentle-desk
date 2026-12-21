// The phone's shell rules that keep the app out from under the system's own bars
// (the maintainer's report on 0.9.4: «lo de la app se fue abajo de los botones de
// control del celular» - the composer's lower half drawn under Android's gesture
// bar).
//
// These are read as TEXT, the way `src/chat/chrome-styles.test.ts` reads the
// window's rules: jsdom lays nothing out, so what CAN be pinned is the rule the
// shell states - that the page asks for the whole screen, and that every element
// anchored to an edge pads the system's inset WITH A FLOOR, because an installed
// Android PWA can answer `env(safe-area-inset-bottom)` with 0 while still drawing
// the page under its bar.

import { describe, expect, it } from 'vitest'
import THEME_CSS from '../../src/theme.css?raw'
import INDEX from '../index.html?raw'
import MANIFEST from '../public/manifest.webmanifest?raw'
import PHONE_CSS from './phone.css?raw'
import TUNE_SOURCE from './composer/Tune.svelte?raw'

/** The body of the first rule whose selector is exactly `selector`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

/** The body of `.pwa-app`, the shell. */
function shell(): string {
  return ruleIn(PHONE_CSS, '.pwa-app')
}

describe('the page asks for the whole screen', () => {
  it('declares viewport-fit=cover, which is what makes the insets non-zero at all', () => {
    // Without it a phone with a notch or a gesture bar is left out of the
    // viewport, and every `env(safe-area-inset-*)` below answers 0.
    expect(INDEX).toMatch(/<meta[^>]+name="viewport"/)
    expect(INDEX).toMatch(/viewport-fit=cover/)
  })

  it('is installed standalone, so nothing of the browser chrome is laid out', () => {
    expect(MANIFEST).toContain('"display": "standalone"')
  })
})

describe("the shell keeps out of the system's bars", () => {
  it('pads the top and the bottom of the frame', () => {
    expect(shell()).toContain('padding-top: var(--pwa-top)')
    expect(shell()).toContain('padding-bottom: var(--pwa-bottom)')
  })

  it('pads the sides too, for a notch that is on one in landscape', () => {
    expect(shell()).toContain('padding-left: env(safe-area-inset-left, 0px)')
    expect(shell()).toContain('padding-right: env(safe-area-inset-right, 0px)')
  })

  it('gives the bottom inset a floor, so an answer of 0 still ends above the bar', () => {
    // The defect itself: a padding that trusted the inset alone drew the composer
    // under the gesture bar on a phone that reports 0 for it.
    const supports = PHONE_CSS.match(/@supports \(padding: env\(safe-area-inset-bottom\)\)[\s\S]*?\n\}/)
    expect(supports).not.toBeNull()
    expect(PHONE_CSS).toMatch(/--pwa-bottom: max\(env\(safe-area-inset-bottom, 0px\), \d+px\)/)
    expect(PHONE_CSS).toMatch(/--pwa-top: max\(env\(safe-area-inset-top, 0px\), \d+px\)/)
    // …and a browser without `env()` keeps the plain floor instead of nothing.
    expect(ruleIn(PHONE_CSS, ':root')).toContain('--pwa-bottom: 48px')
  })

  it('gives the floor to every element anchored to an edge, not only the shell', () => {
    // A fixed sheet sits on the viewport's own edge, outside the shell's padding.
    for (const selector of ['.pwa-sheet', '.pwa-full']) {
      const body = ruleIn(PHONE_CSS, selector)
      expect(body, `${selector} pads the system's bar`).toContain('var(--pwa-bottom)')
    }
    expect(ruleIn(PHONE_CSS, '.pwa-sheet')).toContain('var(--pwa-bottom)')
    expect(ruleIn(PHONE_CSS, '.pwa-full')).toContain('var(--pwa-top)')
  })

  it('measures the frame in the dynamic viewport unit, never a static 100vh', () => {
    // `100vh` on Android is the height the page would have with the browser's own
    // bar hidden, which is exactly how a dock ends up below the visible edge.
    expect(shell()).toContain('height: 100dvh')
    expect(PHONE_CSS).not.toMatch(/height:\s*100vh/)
  })
})

describe('the in-app splash (phone-splash S3b)', () => {
  it('is drawn from theme tokens and stops moving when motion is reduced', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-splash')).toContain('var(--bg)')
    expect(PHONE_CSS).toContain('.pwa-splash .wm-cell')
    const reduced = [
      ...PHONE_CSS.matchAll(/@media \(prefers-reduced-motion: reduce\)\s*\{([\s\S]*?)\n\}/g),
    ]
      .map((match) => match[1])
      .join('\n')
    expect(reduced).toContain('.pwa-splash')
    expect(reduced).toContain('.pwa-splash-rose')
    expect(reduced).toContain('.wm-cell')
  })

  it('colours the splash wordmark in the rose family, not the theme accent', () => {
    const cell = ruleIn(PHONE_CSS, '.pwa-splash .wm-cell')
    const shadow = ruleIn(PHONE_CSS, '.pwa-splash .wm-shadow')
    expect(cell).toContain('var(--rose)')
    expect(shadow).toContain('var(--rose)')
    expect(cell).toContain('pwa-splash-type')
    const frames = PHONE_CSS.match(/@keyframes pwa-splash-type\s*\{([\s\S]*?)\n\}/)?.[1] ?? ''
    expect(frames).toContain('var(--rose)')
    expect(frames).not.toContain('var(--accent)')
    // The rose token exists in every theme, so the wordmark matches the art.
    expect(THEME_CSS.match(/--rose:\s*#ff76c4;/g)?.length).toBe(6)
  })

  it('does not snap the splash wordmark to coarse pixel edges', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-splash .wordmark svg')).toContain(
      'shape-rendering: geometricPrecision',
    )
  })
})

describe('the chat loading skeleton (phone-chat-states T3/S6)', () => {
  it('uses the theme tokens and only pulses when motion is allowed', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-sk.pwa-skb')).toContain('var(--surface2)')
    expect(ruleIn(PHONE_CSS, '.pwa-sk.pwa-skl')).toContain('var(--surface)')
    expect(PHONE_CSS).toMatch(
      /@media \(prefers-reduced-motion: no-preference\)\s*\{\s*\.pwa-sk\s*\{[^}]*pwa-pulse/,
    )
    expect(ruleIn(PHONE_CSS, '.pwa-load-status .pwa-spin')).toContain('width: 16px')
  })
})

describe('the Tareas sections and cards', () => {
  it('draws small uppercase letter-spaced section eyebrows in the muted tone', () => {
    const eyebrow = ruleIn(PHONE_CSS, '.pwa-todo-group')
    expect(eyebrow).toContain('text-transform: uppercase')
    expect(eyebrow).toMatch(/letter-spacing:\s*0\.0\d+em/)
    expect(eyebrow).toContain('var(--muted)')
  })

  it('draws the task cards on a lighter surface with a rounded corner', () => {
    const card = ruleIn(PHONE_CSS, '.pwa-todo-item')
    expect(card).toContain('var(--surface')
    expect(card).toMatch(/border-radius:\s*12px/)
    expect(card).toMatch(/padding:/)
  })

  it('colors done marks with the success token and in-progress marks with the accent', () => {
    expect(ruleIn(PHONE_CSS, ".pwa-todo-item[data-mark='done'] .pwa-todo-mark")).toContain(
      'var(--success)',
    )
    expect(ruleIn(PHONE_CSS, ".pwa-todo-item[data-mark='in-progress'] .pwa-todo-mark")).toContain(
      'var(--accent)',
    )
  })

  it('keeps the summary counts line muted under the light-on-dark bar', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-task-counts')).toContain('var(--muted)')
    const bar = ruleIn(PHONE_CSS, '.pwa-task-bar')
    expect(bar).toContain('var(--surface2)')
    expect(bar).toMatch(/border-radius:\s*999px/)
    expect(ruleIn(PHONE_CSS, '.pwa-task-bar i')).toContain('var(--accent)')
  })
})

describe('the shared icon button', () => {
  it('keeps a 44px target and the three variants', () => {
    const base = ruleIn(PHONE_CSS, '.pwa-ibtn')
    expect(base).toContain('min-width: 44px')
    expect(base).toContain('min-height: 44px')
    expect(base).toContain('width: 44px')
    expect(base).toContain('height: 44px')
    expect(base).toContain('border-radius: 12px')
    expect(ruleIn(PHONE_CSS, '.pwa-ibtn-primary')).toContain('var(--accent)')
    expect(ruleIn(PHONE_CSS, '.pwa-ibtn-danger')).toContain('var(--danger)')
  })
})

describe('the panel sections (pwa-parity S9)', () => {
  it('draws the panel cards on the surface with 44px review targets', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-panel-file')).toContain('var(--surface2)')
    expect(ruleIn(PHONE_CSS, '.pwa-panel-job')).toContain('border-radius: 12px')
    expect(ruleIn(PHONE_CSS, '.pwa-panel-btn')).toContain('min-height: 44px')
    expect(ruleIn(PHONE_CSS, '.pwa-panel-confirm')).toContain('var(--warning)')
    expect(ruleIn(PHONE_CSS, '.pwa-panel-refused')).toContain('var(--danger)')
    expect(ruleIn(PHONE_CSS, '.pwa-panel-empty')).toContain('var(--muted)')
    expect(ruleIn(PHONE_CSS, '.pwa-panel-btn.pwa-panel-primary')).toContain('var(--accent)')
    const heading = ruleIn(PHONE_CSS, '.pwa-panel-h')
    expect(heading).toContain('font-size: 11px')
    expect(heading).toContain('letter-spacing: 0.06em')
  })
})

describe('the files tab and adopt face (pwa-parity S10)', () => {
  it('lets the five-tab switch scroll instead of squeezing its labels', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-seg')).toContain('overflow-x: auto')
    expect(ruleIn(PHONE_CSS, '.pwa-sg')).toContain('white-space: nowrap')
  })

  it('draws the file rows and search as 44px targets and the viewer as read-only lines', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-file-row')).toContain('min-height: 44px')
    expect(ruleIn(PHONE_CSS, '.pwa-files-search')).toContain('min-height: 44px')
    const box = ruleIn(PHONE_CSS, '.pwa-files')
    expect(box).toContain('flex: 1 1 0')
    expect(box).toContain('min-height: 0')
    expect(box).toContain('overflow-y: auto')
    expect(ruleIn(PHONE_CSS, '.pwa-code-n')).toContain('user-select: none')
    expect(ruleIn(PHONE_CSS, '.pwa-file-md .md')).toContain('overflow-wrap: anywhere')
    expect(ruleIn(PHONE_CSS, '.pwa-adopt-path')).toContain('overflow-wrap: anywhere')
  })
})

describe('the tuning sheet (pwa-parity S9 design)', () => {
  it('layers the sheet and its scrim over the dock instead of under it', () => {
    for (const selector of ['.pwa-scrim', '.pwa-sheet']) {
      expect(ruleIn(PHONE_CSS, selector), selector).toContain('z-index: 20')
    }
  })

  it('scrolls the tune body once and pins the footer out of the scroll', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-sheet-tune')).toContain('overflow: hidden')
    expect(ruleIn(PHONE_CSS, '.pwa-sheet-tune > :not(.pwa-tune-body)')).toContain('flex: none')
    const body = ruleIn(PHONE_CSS, '.pwa-tune-body')
    expect(body).toContain('min-height: 0')
    expect(body).toContain('overflow-y: auto')
    expect(body).toContain('overscroll-behavior: contain')
    // The list inside the tune body does not cap and scroll on its own, so no
    // row is ever cut at a fixed height; the shared workspace picker keeps its cap.
    expect(ruleIn(PHONE_CSS, '.pwa-tune-body .pwa-wslist')).toContain('max-height: none')
    expect(ruleIn(PHONE_CSS, '.pwa-wslist')).toContain('max-height: 160px')
    expect(ruleIn(PHONE_CSS, '.pwa-tune-head')).toContain('display: flex')
  })

  it('aligns the tune bar with the dock inset and keeps a 44px touch target', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-tune')).toContain('padding: 2px 12px 6px')
    expect(ruleIn(PHONE_CSS, '.pwa-tune-btn')).toContain('min-height: 44px')
  })

  it('renders the tune sheet with its header and body around the dialog', () => {
    const tune = TUNE_SOURCE
    expect(tune).toContain('sheetClass="pwa-sheet-tune"')
    expect(tune).toContain('class="pwa-tune-head"')
    expect(tune).toContain('class="pwa-tune-body"')
    expect(tune.indexOf('pwa-tune-head')).toBeLessThan(tune.indexOf('pwa-tune-body'))
    expect(tune.indexOf('copy.close')).toBeLessThan(tune.indexOf('pwa-tune-body'))
  })
})

describe('the safe settings screen (pwa-parity S11, T13b)', () => {
  it('draws mobile cards on the surface with 44px targets and existing tokens', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-settings-card')).toContain('var(--surface)')
    const select = ruleIn(PHONE_CSS, '.pwa-settings-select')
    expect(select).toContain('min-height: 44px')
    expect(select).toContain('flex: 1')
    expect(ruleIn(PHONE_CSS, '.pwa-settings-toggle')).toContain('min-height: 44px')
    expect(ruleIn(PHONE_CSS, '.pwa-settings-btn')).toContain('min-height: 44px')
    expect(ruleIn(PHONE_CSS, '.pwa-settings-switch[data-on=\'true\']')).toContain('var(--accent)')
    expect(ruleIn(PHONE_CSS, '.pwa-settings-ok')).toContain('var(--success)')
    expect(ruleIn(PHONE_CSS, '.pwa-settings-error')).toContain('var(--danger)')
    const heading = ruleIn(PHONE_CSS, '.pwa-settings-h')
    expect(heading).toContain('font-size: 11px')
    expect(heading).toContain('text-transform: uppercase')
  })
})

describe('the profile tab (pwa-parity S11, T13c)', () => {
  it('draws read-only cards on the surface with 44px targets and existing tokens', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-profile-card')).toContain('var(--surface)')
    expect(ruleIn(PHONE_CSS, '.pwa-profile-select')).toContain('min-height: 44px')
    expect(ruleIn(PHONE_CSS, '.pwa-profile-mode')).toContain('min-height: 44px')
    expect(ruleIn(PHONE_CSS, '.pwa-profile-btn')).toContain('min-height: 44px')
    expect(ruleIn(PHONE_CSS, '.pwa-profile-confirm')).toContain('var(--warning)')
    expect(ruleIn(PHONE_CSS, '.pwa-profile-error')).toContain('var(--danger)')
    expect(ruleIn(PHONE_CSS, '.pwa-profile-answer')).toContain('var(--accent)')
    const heading = ruleIn(PHONE_CSS, '.pwa-profile-h')
    expect(heading).toContain('font-size: 11px')
    expect(heading).toContain('text-transform: uppercase')
  })
})

describe('the diagram card (pwa-parity S12, T14)', () => {
  it('scrolls a wide SVG and source inside the phone width with a 44px retry', () => {
    expect(ruleIn(PHONE_CSS, '.pwa-dg')).toContain('min-width: 0')
    expect(ruleIn(PHONE_CSS, '.pwa-dg-svg')).toContain('overflow-x: auto')
    expect(ruleIn(PHONE_CSS, '.pwa-dg-svg svg')).toContain('max-width: 100%')
    expect(ruleIn(PHONE_CSS, '.pwa-dg .dg-src')).toContain('overflow-x: auto')
    expect(ruleIn(PHONE_CSS, '.pwa-dg-retry')).toContain('min-height: 44px')
  })
})

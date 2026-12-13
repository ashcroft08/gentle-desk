// The rail's one bubble, drawn the house's way (thread-navigation S4, the
// maintainer's real window): it opened as a LIGHT bubble with dark text, while
// every tooltip in the app is the dark surface the profile tab's ProfileTip set -
// surface2, a border, the text colour, the house's shadow, radius 8, 12 px.
//
// jsdom lays nothing out, and this project's Vitest turns every stylesheet but
// theme.css/app.css into an empty module, so the rule is read as TEXT out of the
// component's own `<style>` block with its comments stripped - the way
// `profile/ProfileTip.test.ts` reads it. What the test checks in the DOM is the
// class the component draws; what that class looks like is pinned here.
import '../test-support/dom-env'
import { afterEach, describe, expect, it } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import RailTip from './RailTip.svelte'
import SOURCE from './RailTip.svelte?raw'

const TEXT = 'arregla la flecha del hilo'

/** The component's own sheet, without the prose that explains it. */
const SHEET = SOURCE.slice(SOURCE.indexOf('<style>'), SOURCE.indexOf('</style>')).replace(
  /\/\*[\s\S]*?\*\//g,
  '',
)

/** The body of the rule whose selector is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = SHEET.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

/** The bubble, open on a tip, as the rail draws it. */
function draw(): void {
  render(RailTip, { props: { tipId: 'rail-tip-1', tip: { text: TEXT, top: 40 } } })
}

afterEach(cleanup)

describe('the bubble is the house`s dark tooltip', () => {
  it('takes the profile tab`s own surface: background, border, text and shadow', () => {
    const tip = rule('.rail-tip')

    expect(tip).toContain('background: var(--surface2)')
    expect(tip).toContain('border: 1px solid var(--border)')
    expect(tip).toContain('color: var(--text)')
    expect(tip).toContain('box-shadow: var(--shadow)')
  })

  it('keeps the house`s radius and 12 px text', () => {
    const tip = rule('.rail-tip')

    expect(tip).toContain('border-radius: 8px')
    expect(tip).toContain('font-size: 12px')
  })

  it('never draws dark text on a light face, so the two are not swapped back', () => {
    const tip = rule('.rail-tip')

    expect(tip).not.toContain('background: var(--text)')
    expect(tip).not.toContain('color: var(--bg)')
  })

  it('draws that face under its own class, as the rail`s rule does', async () => {
    draw()
    const tip = screen.getByRole('tooltip')

    expect(tip.classList.contains('rail-tip')).toBe(true)
    expect(tip.classList.contains('on')).toBe(true)
    expect(tip.textContent).toBe(TEXT)
  })
})

describe('what the bubble already promised', () => {
  it('is as wide as its text, capped, so it never wraps word by word', () => {
    const tip = rule('.rail-tip')

    expect(tip).toContain('width: max-content')
    expect(tip).toContain('max-width: 280px')
  })

  it('hangs from the lane`s left edge, so it grows towards the text', () => {
    const tip = rule('.rail-tip')

    expect(tip).toContain('right: calc(100% + 10px)')
    expect(tip).toContain('pointer-events: none')
  })
})

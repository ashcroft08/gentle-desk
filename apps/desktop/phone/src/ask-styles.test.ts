// The phone's question zone must stay reachable when a review consent prompt is
// longer than the screen (maintainer's report: «en telefono es imposible bajar
// ... puedo darle a la opcion 1 pero no a las otras»). The zone is a sibling of
// the thread inside a clipped frame, so without its own bounded height and
// overflow the lower options sit below the clipped viewport with nothing left
// to scroll.
//
// jsdom lays nothing out, so the rule the sheet states is read as TEXT.

import { describe, expect, it } from 'vitest'
import PHONE_CSS from './phone.css?raw'

/** The body of the first rule whose selector is exactly `selector`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

describe('the question zone can scroll', () => {
  it('caps its height against the dynamic viewport and scrolls inside', () => {
    const ask = ruleIn(PHONE_CSS, '.pwa-ask')

    expect(ask).toContain('max-height:')
    expect(ask).toContain('overflow-y: auto')
    expect(ask).toContain('-webkit-overflow-scrolling: touch')
    expect(ask).toContain('overscroll-behavior: contain')
    // A static viewport unit would be taller than the visible screen on Android.
    expect(ask).not.toMatch(/max-height:[^;]*\b100vh\b/)
  })

  it('shrinks as a flex item so it never pushes past the frame', () => {
    const ask = ruleIn(PHONE_CSS, '.pwa-ask')

    // `flex: none` made the zone keep its content height even when header, chrome
    // and 60dvh exceeded the frame, pushing the lower options under the nav bar.
    expect(ask).toContain('flex: 0 1 auto')
    expect(ask).toContain('min-height: 0')
    expect(ask).not.toContain('flex: none')
  })
})

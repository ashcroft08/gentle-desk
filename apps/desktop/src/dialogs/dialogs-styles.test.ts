// The review consent question carries a long explanation, so on desktop its
// modal must be wider than the generic 440px card and no dialog may grow past
// the window (maintainer's report: «es muy grande la informacion en desktop
// deberia hacerse mas ancho el modal»). The window clips (`overflow: clip` on
// html/body/#app), so a card with no height bound loses its own buttons past the
// bottom edge.
//
// jsdom lays nothing out, so the rules the sheet states are read as TEXT.

import { describe, expect, it } from 'vitest'
import { APP_CSS } from '../styles/sheet'

/** The body of the first rule whose selector is exactly `selector`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

describe('the dialog card stays inside the window', () => {
  it('bounds its height and scrolls its content', () => {
    const dlg = ruleIn(APP_CSS, '.dlg')

    expect(dlg).toContain('max-height:')
    expect(dlg).toContain('overflow-y: auto')
    expect(dlg).toContain('overscroll-behavior: contain')
  })

  it('offers a wider variant for long questions', () => {
    const wide = ruleIn(APP_CSS, '.dlg.wide')

    expect(wide).toContain('width: min(760px, calc(100vw - 48px))')
  })

  it('gives the Perfil modal its own wider card while the other view modals keep 760px', () => {
    const profile = ruleIn(APP_CSS, '.dlg.view-modal.profile-wide')

    expect(profile).toContain('width: min(1080px, calc(100vw - 48px))')
    expect(ruleIn(APP_CSS, '.dlg.wide')).toContain('width: min(760px, calc(100vw - 48px))')
  })

  it('keeps the Perfil modal at the fixed view-modal height and lets the Usage modal fit its content', () => {
    const modal = ruleIn(APP_CSS, '.dlg.view-modal')
    expect(modal).toContain('height: min(680px, calc(100vh - 48px))')
    expect(modal).toContain('max-height: calc(100vh - 48px)')

    const fit = ruleIn(APP_CSS, '.dlg.view-modal.fit')
    expect(fit).toContain('height: auto')
    expect(fit).toContain('max-height: calc(100vh - 48px)')

    const fitBody = ruleIn(APP_CSS, '.dlg.view-modal.fit .vm-body')
    expect(fitBody).toContain('flex: 1 1 auto')
  })
})

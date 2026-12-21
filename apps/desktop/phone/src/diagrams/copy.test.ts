// The phone diagram card's words (pwa-parity S12, T14): every state in English
// and Spanish, and the one sentence each refusal is shown with.

import { describe, expect, it } from 'vitest'
import { diagramCopy, diagramFailureText } from './copy'

describe('the diagram card copy', () => {
  it('words every state in English and Spanish', () => {
    const en = diagramCopy('en')
    const es = diagramCopy('es')

    for (const key of ['loading', 'notInstalled', 'renderFailed', 'busy', 'network', 'retry'] as const) {
      expect(es[key], key).not.toBe(en[key])
      expect(es[key].trim(), key).not.toBe('')
      expect(en[key].trim(), key).not.toBe('')
    }
    expect(en.tag).toBe('D2')
    expect(es.tag).toBe('D2')
    expect(en.notInstalled).toContain('Settings › General')
    expect(es.notInstalled).toContain('Ajustes › General')
  })

  it('maps each failure to its sentence, with no false success', () => {
    const en = diagramCopy('en')
    const es = diagramCopy('es')

    expect(diagramFailureText(en, 'unavailable')).toBe(en.notInstalled)
    expect(diagramFailureText(es, 'unavailable')).toBe(es.notInstalled)
    expect(diagramFailureText(en, 'refused')).toBe(en.renderFailed)
    expect(diagramFailureText(en, 'busy')).toBe(en.busy)
    expect(diagramFailureText(en, 'tooMany')).toBe(en.busy)
    expect(diagramFailureText(en, 'network')).toBe(en.network)
    expect(diagramFailureText(en, 'forbidden')).toBe(en.renderFailed)
    expect(diagramFailureText(en, null)).toBe(en.renderFailed)
  })
})

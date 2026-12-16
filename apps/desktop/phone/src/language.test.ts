// The phone's language selection (phone-splash S1): the desktop's chosen
// language wins whenever a snapshot carries it, and the phone's own language is
// only the fallback before the first snapshot arrives.

import { describe, expect, it } from 'vitest'
import { resolvePhoneLanguage } from './language'

describe('the phone language resolution (S1)', () => {
  it('follows the desktop language even when the phone asks for another', () => {
    expect(resolvePhoneLanguage('es', 'en-US')).toBe('es')
    expect(resolvePhoneLanguage('en', 'es-ES')).toBe('en')
  })

  it('falls back to the phone language when no snapshot carries one', () => {
    expect(resolvePhoneLanguage(null, 'en-US')).toBe('en')
    expect(resolvePhoneLanguage(undefined, 'es-AR')).toBe('es')
    expect(resolvePhoneLanguage(null, 'es')).toBe('es')
    expect(resolvePhoneLanguage(null, 'fr-FR')).toBe('en')
    expect(resolvePhoneLanguage(null, null)).toBe('en')
  })
})

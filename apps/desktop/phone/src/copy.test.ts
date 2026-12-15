// The phone's notification offer words (web-push T5): both columns exist, say the
// artboard's states and keep the machine's labels in their own language.

import { describe, expect, it } from 'vitest'
import { phoneCopy } from './copy'

describe('the push offer copy', () => {
  it('has the artboard labels in Spanish and English', () => {
    const es = phoneCopy('es')
    const en = phoneCopy('en')

    expect(es.pushActivate).toBe('Activar avisos')
    expect(es.pushDeactivate).toBe('Desactivar avisos')
    expect(es.pushRetry).toBe('Volver a intentar')
    expect(en.pushActivate).toBe('Turn on notifications')
    expect(en.pushDeactivate).toBe('Turn off notifications')
    expect(en.pushRetry).toBe('Try again')
    expect(es.pushInstallSteps).toHaveLength(3)
    expect(en.pushInstallSteps).toHaveLength(3)
  })

  it('fills every push word in both languages with nothing left from the other', () => {
    const es = phoneCopy('es')
    const en = phoneCopy('en')
    const words = [
      'pushInstallTitle',
      'pushInstallBody',
      'pushOfferTitle',
      'pushOfferBody',
      'pushActivate',
      'pushOfferNote',
      'pushActiveTitle',
      'pushActiveBody',
      'pushDeactivate',
      'pushDeniedTitle',
      'pushDeniedBody',
      'pushRetry',
      'pushTooMany',
      'pushUnavailable',
      'pushNetwork',
      'pushRefused',
    ] as const

    for (const word of words) {
      expect(es[word], word).not.toBe(en[word])
      expect(es[word].trim(), word).not.toBe('')
      expect(en[word].trim(), word).not.toBe('')
    }
  })
})

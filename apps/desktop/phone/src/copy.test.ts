// The phone's notification offer words (web-push T5): both columns exist, say the
// artboard's states and keep the machine's labels in their own language.

import { describe, expect, it } from 'vitest'
import { pushCopy } from './push/copy'

describe('the push offer copy', () => {
  it('has the artboard labels in Spanish and English', () => {
    const es = pushCopy('es')
    const en = pushCopy('en')

    expect(es.pushActivate).toBe('Activar avisos')
    expect(es.pushDeactivate).toBe('Desactivar avisos')
    expect(es.pushRetry).toBe('Volver a intentar')
    expect(es.pushBellOn).toBe('Avisos: activos')
    expect(es.pushBellOff).toBe('Avisos: apagados')
    expect(en.pushActivate).toBe('Turn on notifications')
    expect(en.pushDeactivate).toBe('Turn off notifications')
    expect(en.pushRetry).toBe('Try again')
    expect(en.pushBellOn).toBe('Notifications: active')
    expect(en.pushBellOff).toBe('Notifications: off')
    expect(es.pushInstallSteps).toHaveLength(3)
    expect(en.pushInstallSteps).toHaveLength(3)
  })

  it('fills every push word in both languages with nothing left from the other', () => {
    const es = pushCopy('es')
    const en = pushCopy('en')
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
      'pushBellOn',
      'pushBellOff',
    ] as const

    for (const word of words) {
      expect(es[word], word).not.toBe(en[word])
      expect(es[word].trim(), word).not.toBe('')
      expect(en[word].trim(), word).not.toBe('')
    }
  })
})

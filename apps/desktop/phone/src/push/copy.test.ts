// The active card's note (web-push T5, T6 advisory 2): changing the secret key
// on the computer drops the subscription, so the phone says notifications turn
// off and must be activated again.

import { describe, expect, it } from 'vitest'
import { pushCopy } from './copy'

describe('the active card note', () => {
  it('says in Spanish that changing the secret key turns notifications off', () => {
    expect(pushCopy('es').pushActiveNote).toBe(
      'Si cambiás la clave secreta en la computadora, los avisos se apagan y tenés que activarlos de nuevo.',
    )
  })

  it('says the same in English', () => {
    expect(pushCopy('en').pushActiveNote).toBe(
      'If you change the secret key on the computer, notifications turn off and you have to turn them on again.',
    )
  })
})

describe('the offer note (T13b)', () => {
  it('points to the settings screen in the app as well as the computer', () => {
    expect(pushCopy('es').pushOfferNote).toContain('Ajustes en esta app')
    expect(pushCopy('en').pushOfferNote).toContain('Settings in this app')
  })
})

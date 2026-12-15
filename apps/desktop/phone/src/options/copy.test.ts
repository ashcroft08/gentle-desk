// The chat options words (phone-new-chat S5, T3; artboard states H-I) in both
// languages: the row's trigger, the sheet, the header line, the confirm and the
// toast after a close.

import { describe, expect, it } from 'vitest'
import { optionsCopy } from './copy'

describe('the chat options copy', () => {
  it('has the artboard words in Spanish and English', () => {
    const es = optionsCopy('es')
    const en = optionsCopy('en')

    expect(es.trigger).toBe('Opciones del chat')
    expect(es.open).toBe('Abrir')
    expect(es.close).toBe('Cerrar chat')
    expect(es.closeNote).toBe(
      'Se cierra en la computadora. La conversación queda guardada en Historial y la podés retomar.',
    )
    expect(es.quiet('2 h')).toBe('sin actividad hace 2 h')
    expect(es.quietNow).toBe('sin actividad ahora')
    expect(es.confirmTitle).toBe('¿Cerrar un chat que está trabajando?')
    expect(es.confirmBody('Curriculum: armar la carta')).toContain(
      '«Curriculum: armar la carta» está respondiendo.',
    )
    expect(es.confirm).toBe('Detener y cerrar')
    expect(es.cancel).toBe('Cancelar')
    expect(es.closed).toBe('Chat cerrado')

    expect(en.trigger).toBe('Chat options')
    expect(en.open).toBe('Open')
    expect(en.close).toBe('Close chat')
    expect(en.closeNote).toContain('stays in History')
    expect(en.quiet('2 h')).toBe('quiet for 2 h')
    expect(en.quietNow).toBe('quiet now')
    expect(en.confirmTitle).toBe('Close a working chat?')
    expect(en.confirmBody('Curriculum: armar la carta')).toContain(
      '“Curriculum: armar la carta” is replying.',
    )
    expect(en.confirm).toBe('Stop and close')
    expect(en.cancel).toBe('Cancel')
    expect(en.closed).toBe('Chat closed')
  })

  it('fills every word in both languages with nothing left from the other', () => {
    const es = optionsCopy('es')
    const en = optionsCopy('en')
    const words = [
      'trigger',
      'open',
      'close',
      'closeNote',
      'quietNow',
      'confirmTitle',
      'confirm',
      'cancel',
      'closed',
    ] as const

    for (const word of words) {
      expect(es[word], word).not.toBe(en[word])
      expect(es[word].trim(), word).not.toBe('')
      expect(en[word].trim(), word).not.toBe('')
    }
  })
})

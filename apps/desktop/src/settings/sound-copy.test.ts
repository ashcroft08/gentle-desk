import { describe, expect, it } from 'vitest'
import { soundCopy } from './sound-copy'

describe('the notification sounds copy', () => {
  it('speaks both languages with the same shape and real translations', () => {
    const en = soundCopy('en')
    const es = soundCopy('es')
    expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort())
    expect(Object.keys(es.alerts).sort()).toEqual(Object.keys(en.alerts).sort())
    expect(es.title).toBe('Sonidos')
    expect(en.title).toBe('Sounds')
    expect(es.toneAttention).toBe('Atención')
    expect(es.chooseFileShort).toBe('Archivo…')
    expect(en.chooseFileShort).toBe('File…')
    expect(es.alerts.failure).toBe('Algo falló')
    expect(es.testPlayed).not.toBe(en.testPlayed)
    expect(es.testSoundsOff).not.toBe(en.testSoundsOff)
    expect(es.sharedNote).toContain('notifications.json')
  })
})

// The Run panel's bilingual words (embedded-run-panel T2).
import { describe, expect, it } from 'vitest'
import { runCopy } from './run-copy'

describe('the Run panel copy', () => {
  it('names every state and action in both languages', () => {
    const en = runCopy('en')
    const es = runCopy('es')
    expect(en.run).toBe('Run')
    expect(es.run).toBe('Ejecutar')
    expect(en.run).not.toBe(es.run)
    expect(es.label).not.toBe(en.label)
    for (const status of ['idle', 'running', 'exited', 'failed', 'stopped'] as const) {
      expect(en.status[status]).not.toBe('')
      expect(es.status[status]).not.toBe('')
    }
    expect(en.closeTab('npm run dev')).toContain('npm run dev')
    expect(es.closeTab('npm run dev')).toContain('npm run dev')
    expect(en.exitCode(2)).toContain('2')
    expect(es.exitCode(2)).toContain('2')
    expect(en.tabDefault(1)).toContain('1')
    expect(es.tabDefault(1)).toContain('1')
  })
})

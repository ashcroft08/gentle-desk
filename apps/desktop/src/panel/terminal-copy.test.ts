// The Terminal panel's bilingual words (embedded-terminal T2).
import { describe, expect, it } from 'vitest'
import { terminalCopy } from './terminal-copy'

describe('the Terminal panel copy', () => {
  it('names the view Terminal in both languages and every action and state', () => {
    const en = terminalCopy('en')
    const es = terminalCopy('es')
    expect(en.label).toBe('Terminal')
    expect(es.label).toBe('Terminal')
    for (const key of ['tabsLabel', 'addTab', 'loading', 'noTabs', 'noFolder', 'restart', 'loadFailed'] as const) {
      expect(en[key]).not.toBe('')
      expect(es[key]).not.toBe('')
      expect(es[key]).not.toBe(en[key])
    }
    for (const status of ['starting', 'running', 'exited', 'failed'] as const) {
      expect(en.status[status]).not.toBe('')
      expect(es.status[status]).not.toBe('')
    }
    expect(en.closeTab('Terminal 1')).toContain('Terminal 1')
    expect(es.closeTab('Terminal 1')).toContain('Terminal 1')
    expect(en.exitCode(2)).toContain('2')
    expect(es.exitCode(2)).toContain('2')
    expect(en.tabDefault(1)).toContain('1')
    expect(es.tabDefault(1)).toContain('1')
  })
})

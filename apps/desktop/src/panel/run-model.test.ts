// The Run panel's pure rules (embedded-run-panel T2): tab title from the
// command, outcome status from the finished notice, task/run status, bounded
// output and per-workspace command history.
import { describe, expect, it } from 'vitest'
import {
  MAX_RUN_LINES,
  MAX_RUN_TITLE,
  activeAfterClose,
  appendRunLine,
  newRunTab,
  rememberCommand,
  statusFromFinished,
  titleFromCommand,
} from './run-model'

describe('the run tab model', () => {
  it('titles a tab from the command and clips an overlong one', () => {
    expect(titleFromCommand('  npm run dev  ')).toBe('npm run dev')
    expect(titleFromCommand('   ')).toBe('')
    const long = 'x'.repeat(MAX_RUN_TITLE + 10)
    const title = titleFromCommand(long)
    expect(title.length).toBeLessThanOrEqual(MAX_RUN_TITLE)
    expect(title.endsWith('\u2026')).toBe(true)
  })

  it('maps the finished notice to exited, failed or stopped honestly', () => {
    const base = { run_id: 'r', stopped: false, timed_out: false, error: null, elapsed_ms: 10 }
    expect(statusFromFinished({ ...base, exit_code: 0 })).toBe('exited')
    expect(statusFromFinished({ ...base, exit_code: 2 })).toBe('failed')
    expect(statusFromFinished({ ...base, exit_code: null })).toBe('failed')
    expect(statusFromFinished({ ...base, exit_code: 0, timed_out: true })).toBe('failed')
    expect(statusFromFinished({ ...base, exit_code: 0, error: 'boom' })).toBe('failed')
    expect(statusFromFinished({ ...base, exit_code: 1, stopped: true })).toBe('stopped')
  })

  it('keeps a bounded output tail and marks it truncated', () => {
    const tab = newRunTab('run-1')
    for (let i = 0; i < MAX_RUN_LINES + 5; i++) {
      appendRunLine(tab, i + 1, i % 2 === 0 ? 'stdout' : 'stderr', `line ${i}`)
    }
    expect(tab.lines.length).toBe(MAX_RUN_LINES)
    expect(tab.truncated).toBe(true)
    expect(tab.lines[0].text).toBe('line 5')
    expect(tab.lines.at(-1)?.text).toBe(`line ${MAX_RUN_LINES + 4}`)
  })

  it('records per-workspace history most recent first without duplicates and bounded', () => {
    let history: string[] = []
    history = rememberCommand(history, 'npm run dev')
    history = rememberCommand(history, 'npm test')
    history = rememberCommand(history, 'npm run dev')
    expect(history).toEqual(['npm run dev', 'npm test'])
    history = rememberCommand(history, '   ')
    expect(history).toEqual(['npm run dev', 'npm test'])
    for (let i = 0; i < 30; i++) history = rememberCommand(history, `cmd ${i}`)
    expect(history.length).toBeLessThanOrEqual(20)
    expect(history[0]).toBe('cmd 29')
  })

  it('lands on the next neighbour, then the previous one, then none when a tab closes', () => {
    const tabs = [newRunTab('a'), newRunTab('b'), newRunTab('c')]
    expect(activeAfterClose(tabs, 1)).toBe('c')
    expect(activeAfterClose(tabs, 2)).toBe('b')
    expect(activeAfterClose([newRunTab('solo')], 0)).toBeNull()
  })
})

// The Updates pane's command lines (updates-by-home S4): the ONE mirror on the web
// side of the table Rust runs (`apps/desktop/src-tauri/src/terminal.rs`,
// `action_args`). The pane draws these lines; Rust still builds the command it
// runs, and these literals are the same ones `terminal.rs`'s tests pin, so a
// drift on either side is a failing test.
import { describe, expect, it } from 'vitest'
import { commandAction, commandLine } from './update-commands'

describe('the update commands', () => {
  it('names the three lines of the Rust table, byte for byte', () => {
    const table = [
      ['UpdateExtensions', 'gentle-shell update --extensions'],
      ['Update', 'gentle-shell update'],
      ['UpgradeShell', 'gentle-shell upgrade'],
    ] as const

    for (const [action, line] of table) {
      expect(commandLine(action), action).toBe(line)
    }
    // None is pi's: the desk only runs gentle-shell.
    for (const action of ['Update', 'UpdateExtensions', 'UpgradeShell'] as const) {
      expect(commandLine(action).startsWith('pi ')).toBe(false)
    }
  })

  it("maps a row's own action onto the table", () => {
    expect(commandAction('update')).toBe('Update')
    expect(commandAction('upgrade')).toBe('UpgradeShell')
    // The pi row's own action runs `gentle-shell update`.
    expect(commandLine(commandAction('update'))).toBe('gentle-shell update')
  })
})

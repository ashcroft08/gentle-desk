// The Updates pane's command lines (updates-by-home S4): the ONE mirror on the web
// side of the table Rust runs. Rust owns the command it actually starts
// (`apps/desktop/src-tauri/src/terminal.rs`, `action_args`); this module only
// answers what that command WILL be, so the pane can draw it under the button.
//
// The table, byte for byte (`terminal.rs`'s own literals):
//
//   action              command
//   update extensions   `gentle-shell update --extensions`
//   update              `gentle-shell update`
//   update Gentle Shell `gentle-shell upgrade`
import type { RowAction } from './updates'

/**
 * The three Updates actions of the table. They are named as the contract's
 * `TerminalActionView` names them, so the pane and Rust cannot drift on the word.
 */
export type UpdateCommandAction = 'Update' | 'UpdateExtensions' | 'UpgradeShell'

/** The shell's own command for each action on the isolated home. */
const COMMANDS: Record<UpdateCommandAction, string> = {
  UpdateExtensions: 'gentle-shell update --extensions',
  Update: 'gentle-shell update',
  UpgradeShell: 'gentle-shell upgrade',
}

/** The exact line `action` runs. */
export function commandLine(action: UpdateCommandAction): string {
  return COMMANDS[action]
}

/** The table's action for a row's own action, so the pane names it once. */
export function commandAction(action: RowAction): UpdateCommandAction {
  return action === 'upgrade' ? 'UpgradeShell' : 'Update'
}

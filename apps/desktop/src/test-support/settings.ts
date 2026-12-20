// The Settings dialog's test harness: the dialog opened the way the user opens
// it (the footer's gear, through the real Sidebar), and the three readers the
// dialog tests share - the rail, the one pane, and a pick of a section. Kept in
// one place so the dialog's own test files stay about their own rules.
import { fireEvent, render, screen, within } from '@testing-library/svelte'
import { expect, vi } from 'vitest'
import type {
  SettingsSnapshot_Serialize as SettingsSnapshot,
  ShellView,
  ViewState_Serialize as ViewState,
} from '../contract/bindings'
import Sidebar from '../sidebar/Sidebar.svelte'
import { PANEL_ID } from '../settings/sections'
import { serveSidebar } from './sidebar'
import { handlerArgs, setHandler, viewState } from './tauri-mock'

/** The gear's name and the dialog's title. */
export const SETTINGS_LABEL = 'Settings'

/** A shell view with what a dialog test needs, overridable field by field. */
export function shell(over: Partial<ShellView> = {}): ShellView {
  return {
    launcher_found: true,
    install: { type: 'Idle' },
    ...over,
  }
}

/**
 * The Settings dialog, opened from the footer gear, over the pushed state a test
 * gives: the shell it reports, the version this run runs as, and any other slice
 * the dialog draws (0.1.12's auth and updates).
 *
 * `snapshot` is what the dialog's ONE read answers (settings-snapshot): the
 * plain object gathered from the same view unless the test says otherwise, and a
 * promise when the test wants to hold the answer and watch the dialog meanwhile.
 */
export async function openSettings(
  over: Partial<ShellView> = {},
  appVersion: string | null = '0.1.9',
  view: Partial<ViewState> = {},
  snapshot?: SettingsSnapshot | Promise<SettingsSnapshot>,
): Promise<HTMLElement> {
  const pushed = viewState({ shell: shell(over), total_sessions: 1, app_version: appVersion, ...view })
  serveSidebar({ view: pushed })
  setHandler('settings_snapshot', () => snapshot ?? snapshotOf(pushed))
  render(Sidebar, { props: { settingsOpen: true } })
  const dialog = await screen.findByRole('dialog')
  // Let the sidebar's first view push land so the dialog draws the pushed
  // updates/auth slices, not the empty pre-read ones.
  await vi.waitFor(() => expect(screen.getByRole('button', { name: /New session|Nueva sesión/ })).toBeTruthy())
  return dialog
}

/**
 * The snapshot `gather` would produce from one pushed slice: the same fields,
 * read the same way, so a test that only wants the dialog to keep drawing what
 * the push carried gets exactly that.
 */
export function snapshotOf(view: ViewState): SettingsSnapshot {
  return {
    theme: view.theme,
    font: view.font,
    font_size: view.font_size,
    language: view.language,
    notifications: view.notifications,
    terminal_prefs: view.terminal_prefs,
    editor_prefs: view.editor_prefs,
    config_folder: null,
    shell: view.shell,
    app_version: view.app_version,
    open_chats: view.open_chats,
    config_notice: view.config_notice,
    auth: view.auth,
    updates: view.updates,
    // The environment check has not run in a pushed slice (0.9.0 general T2):
    // the dialog's own load is what reads it, so a test that only wants the push
    // drawn sets this when it cares.
    general: { tools: [], checked_ms: null },
  }
}

/** The rail's entries, in the order the dialog draws them. */
export function rail(dialog: HTMLElement): HTMLElement[] {
  return within(dialog).getAllByRole('tab')
}

/**
 * The dialog's own pane: only the selected section is there. Read by id, so a
 * section that draws a panel of its own inside this one cannot be mistaken for
 * it.
 */
export function pane(dialog: HTMLElement): HTMLElement {
  const found = within(dialog)
    .getAllByRole('tabpanel')
    .find((panel) => panel.id === PANEL_ID)
  if (found === undefined) throw new Error('the dialog drew no pane')
  return found
}

/** Picks a section in the rail, the way the user does. */
export async function pick(dialog: HTMLElement, name: string): Promise<void> {
  await fireEvent.click(within(dialog).getByRole('tab', { name }))
}

/** The intents the bridge received, oldest first. */
export function intents(): unknown[] {
  return handlerArgs('dispatch_intent').map((args) => args.intent)
}

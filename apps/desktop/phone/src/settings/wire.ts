// The wire half of the phone's safe settings actions (pwa-parity S11, T13b):
// the route each one posts to and the exact body it carries. Pure, like
// `act-wire.ts`, and kept here so that file stays inside the line budget.
import type { ActRequest, SettingsRequest } from '../act'
import {
  SETTINGS_EDITOR_RESET_URL,
  SETTINGS_EDITOR_URL,
  SETTINGS_FONT_URL,
  SETTINGS_IMPORT_URL,
  SETTINGS_LANGUAGE_URL,
  SETTINGS_NOTIFICATIONS_URL,
  SETTINGS_PUSH_REMOVE_URL,
  SETTINGS_PUSH_TEST_URL,
  SETTINGS_PUSH_URL,
  SETTINGS_TERMINAL_RESET_URL,
  SETTINGS_TERMINAL_URL,
  SETTINGS_THEME_URL,
} from '../api'

/** Whether `request` is one of the safe settings actions. */
export function isSettingsRequest(request: ActRequest): request is SettingsRequest {
  return request.kind.startsWith('settings')
}

/** The route one settings action posts to. */
export function settingsUrlOf(request: SettingsRequest): string {
  switch (request.kind) {
    case 'settingsImport':
      return SETTINGS_IMPORT_URL
    case 'settingsTheme':
      return SETTINGS_THEME_URL
    case 'settingsFont':
      return SETTINGS_FONT_URL
    case 'settingsLanguage':
      return SETTINGS_LANGUAGE_URL
    case 'settingsNotifications':
      return SETTINGS_NOTIFICATIONS_URL
    case 'settingsTerminal':
      return SETTINGS_TERMINAL_URL
    case 'settingsTerminalReset':
      return SETTINGS_TERMINAL_RESET_URL
    case 'settingsEditor':
      return SETTINGS_EDITOR_URL
    case 'settingsEditorReset':
      return SETTINGS_EDITOR_RESET_URL
    case 'settingsPush':
      return SETTINGS_PUSH_URL
    case 'settingsPushRemove':
      return SETTINGS_PUSH_REMOVE_URL
    case 'settingsPushTest':
      return SETTINGS_PUSH_TEST_URL
  }
}

/** The body one settings action carries: the server's strict shapes, field for
 *  field. Import posts the exported document itself, never a wrapper. */
export function settingsBodyOf(request: SettingsRequest): Record<string, unknown> {
  switch (request.kind) {
    case 'settingsImport':
      return request.document
    case 'settingsTheme':
      return { theme: request.theme }
    case 'settingsFont':
      return { font: request.font, font_size: request.font_size }
    case 'settingsLanguage':
      return { language: request.language }
    case 'settingsNotifications':
      return { mode: request.mode }
    case 'settingsTerminal':
      return { ...request.prefs }
    case 'settingsTerminalReset':
      return {}
    case 'settingsEditor':
      return { ...request.prefs }
    case 'settingsEditorReset':
      return {}
    case 'settingsPush':
      return { enabled: request.enabled }
    case 'settingsPushRemove':
      return { id: request.id }
    case 'settingsPushTest':
      return {}
  }
}

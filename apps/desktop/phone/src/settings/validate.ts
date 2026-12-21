// The strict shape checks of the safe settings view (pwa-parity S11, T13b):
// closed preference enums, account statuses and push devices, kept together so
// `read.ts` stays inside its line budget.
const ENUMS = {
  theme: ['system', 'dark', 'Gentle', 'Gentleman-Cute', 'Gentleman-Sexy', 'light'] as const,
  font: ['system', 'arial', 'verdana', 'georgia'] as const,
  size: ['90', '100', '110', '125'] as const,
  language: ['en', 'es'] as const,
  notifications: ['when-unfocused', 'off'] as const,
  shell: ['auto', 'pwsh', 'windows-powershell', 'cmd', 'git-bash'] as const,
  cursor: ['block', 'underline', 'bar'] as const,
  rightClick: ['smart', 'paste', 'copy'] as const,
  markdown: ['preview', 'split', 'edit'] as const,
  status: ['Ready', 'NotReady', 'Unverified', 'Invalid', 'Error'] as const,
  outcome: ['ok', 'gone', 'throttled', 'refused', 'network'] as const,
  network: ['timeout', 'connect', 'other'] as const,
} as const

function objectOf(value: unknown): Record<string, unknown> | null {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return null
  return value as Record<string, unknown>
}
function boundedString(value: unknown, min: number, max: number): value is string {
  return typeof value === 'string' && value.length >= min && value.length <= max
}
export function oneOf<T extends string>(value: unknown, list: readonly T[]): value is T {
  return typeof value === 'string' && (list as readonly string[]).includes(value)
}
function intIn(value: unknown, min: number, max: number): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value >= min && value <= max
}
function nullableNumber(value: unknown): boolean {
  return value === null || (typeof value === 'number' && Number.isFinite(value))
}
function timestamp(value: unknown): boolean {
  return value === null || (typeof value === 'number' && Number.isFinite(value) && value >= 0)
}
function terminalPrefsOf(value: unknown): boolean {
  const p = objectOf(value)
  return p !== null && oneOf(p.shell, ENUMS.shell) && intIn(p.font_size, 10, 24) &&
    intIn(p.scrollback, 100, 10000) && typeof p.cursor_blink === 'boolean' &&
    oneOf(p.cursor_style, ENUMS.cursor) && oneOf(p.right_click, ENUMS.rightClick)
}
function editorPrefsOf(value: unknown): boolean {
  const p = objectOf(value)
  if (p === null || !oneOf(p.markdown_view, ENUMS.markdown) || !intIn(p.font_size, 10, 24)) return false
  if (p.tab_size !== 2 && p.tab_size !== 4 && p.tab_size !== 8) return false
  return typeof p.word_wrap === 'boolean' && intIn(p.highlight_limit_kb, 32, 1024)
}
function accountRowOf(value: unknown): boolean {
  const row = objectOf(value)
  if (row === null || !boundedString(row.name, 1, 200) || !oneOf(row.status, ENUMS.status)) return false
  return row.reason === undefined || row.reason === null || typeof row.reason === 'string'
}
function pushResultOf(value: unknown): boolean {
  const r = objectOf(value)
  if (r === null || !oneOf(r.outcome, ENUMS.outcome)) return false
  if (r.status !== undefined && r.status !== null && !intIn(r.status, 100, 599)) return false
  if (r.network !== undefined && r.network !== null && !oneOf(r.network, ENUMS.network)) return false
  return nullableNumber(r.at_ms)
}
function pushDeviceOf(value: unknown): boolean {
  const d = objectOf(value)
  if (d === null || !boundedString(d.label, 1, 200) || !timestamp(d.created_at)) return false
  if (d.last_push_at !== undefined && !nullableNumber(d.last_push_at)) return false
  return d.last_result === undefined || d.last_result === null || pushResultOf(d.last_result)
}

/** The closed enums and nested shapes of `PhoneSettingsView`. */
export const SETTINGS_SHAPE = {
  ENUMS,
  terminalPrefsOf,
  editorPrefsOf,
  accountRowOf,
  pushDeviceOf,
} as const

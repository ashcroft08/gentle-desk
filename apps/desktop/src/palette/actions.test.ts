import { describe, expect, it } from 'vitest'
import { paletteCopy } from './copy'
import { buildPaletteActions, nextTheme } from './actions'

const COPY = paletteCopy('en')

describe('the palette actions', () => {
  it('toggles between light and dark from the effective theme', () => {
    expect(nextTheme('light', false)).toBe('dark')
    expect(nextTheme('light', true)).toBe('dark')
    expect(nextTheme('dark', false)).toBe('light')
    expect(nextTheme('dark', true)).toBe('light')
    expect(nextTheme('system', true)).toBe('light')
    expect(nextTheme('system', false)).toBe('dark')
    expect(nextTheme(undefined, false)).toBe('dark')
    expect(nextTheme('Gentle', false)).toBe('light')
  })

  it('lists the core actions with labels and details', () => {
    const actions = buildPaletteActions({
      copy: COPY,
      language: 'en',
      hasChat: true,
      newChatPath: 'C:\\dev\\one',
      theme: 'dark',
    })
    expect(actions.map((action) => action.id)).toEqual([
      'new-chat',
      'add-workspace',
      'settings',
      'settings-terminal',
      'settings-files',
      'settings-data',
      'notifications',
      'agents',
      'usage',
      'profile',
      'engram',
      'toggle-theme',
      'language-en',
      'language-es',
      'toggle-sidebar',
    ])
    const byId = new Map(actions.map((action) => [action.id, action]))
    expect(byId.get('new-chat')?.label).toBe('New chat')
    expect(byId.get('new-chat')?.detail).toContain('C:\\dev\\one')
    expect(byId.get('settings')?.label).toBe('Open Settings')
    expect(byId.get('settings-terminal')?.label).toBe('Terminal settings')
    expect(byId.get('settings-files')?.label).toBe('Files and editor settings')
    expect(byId.get('settings-data')?.label).toBe('Data and backup settings')
    expect(byId.get('toggle-theme')?.detail).toContain('Dark')
    expect(byId.get('language-en')?.label).toBe('Language: English')
    expect(byId.get('language-es')?.label).toBe('Language: Español')
    expect(byId.get('notifications')?.keywords).toContain('notificaciones')
  })

  it('drops chat-only and workspace-only actions when they cannot run', () => {
    const actions = buildPaletteActions({
      copy: COPY,
      language: 'en',
      hasChat: false,
      newChatPath: null,
      theme: 'light',
    })
    const ids = actions.map((action) => action.id)
    expect(ids).not.toContain('new-chat')
    expect(ids).not.toContain('agents')
    expect(ids).not.toContain('usage')
    expect(ids).not.toContain('profile')
    expect(ids).toContain('settings')
    expect(ids).toContain('notifications')
    expect(ids).toContain('toggle-theme')
    expect(ids).toContain('language-en')
    expect(ids).toContain('language-es')
  })
})

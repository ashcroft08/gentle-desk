// The six conversation tabs (phone-redesign T3, S1; pwa-parity S9, S10, S11):
// Chat | Tareas | Agentes | Panel | Archivos | Perfil, and the keyboard walk the
// tablist promises.

import { describe, expect, it } from 'vitest'
import { CHAT_VIEWS, nextView } from './views'

describe('the conversation tab selection', () => {
  it('draws Chat, Tareas, Agentes, Panel, Archivos and Perfil in that order', () => {
    expect(CHAT_VIEWS).toEqual(['chat', 'tasks', 'agents', 'panel', 'files', 'profile'])
  })

  it('walks the six tabs with the arrow keys, wrapping around', () => {
    expect(nextView('chat', 'ArrowRight')).toBe('tasks')
    expect(nextView('tasks', 'ArrowRight')).toBe('agents')
    expect(nextView('agents', 'ArrowRight')).toBe('panel')
    expect(nextView('panel', 'ArrowRight')).toBe('files')
    expect(nextView('files', 'ArrowRight')).toBe('profile')
    expect(nextView('profile', 'ArrowRight')).toBe('chat')
    expect(nextView('chat', 'ArrowLeft')).toBe('profile')
    expect(nextView('tasks', 'ArrowLeft')).toBe('chat')
    expect(nextView('panel', 'ArrowLeft')).toBe('agents')
    expect(nextView('files', 'ArrowLeft')).toBe('panel')
    expect(nextView('profile', 'ArrowLeft')).toBe('files')
  })

  it('jumps to the first and last tab with Home and End, and ignores other keys', () => {
    expect(nextView('files', 'Home')).toBe('chat')
    expect(nextView('chat', 'End')).toBe('profile')
    expect(nextView('profile', 'End')).toBe('profile')
    expect(nextView('tasks', 'a')).toBeNull()
    expect(nextView('chat', 'Enter')).toBeNull()
  })
})

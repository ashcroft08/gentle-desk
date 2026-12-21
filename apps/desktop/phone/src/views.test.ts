// The five conversation tabs (phone-redesign T3, S1; pwa-parity S9, S10): Chat |
// Tareas | Agentes | Panel | Archivos, and the keyboard walk the tablist promises.

import { describe, expect, it } from 'vitest'
import { CHAT_VIEWS, nextView } from './views'

describe('the conversation tab selection', () => {
  it('draws Chat, Tareas, Agentes, Panel and Archivos in that order', () => {
    expect(CHAT_VIEWS).toEqual(['chat', 'tasks', 'agents', 'panel', 'files'])
  })

  it('walks the five tabs with the arrow keys, wrapping around', () => {
    expect(nextView('chat', 'ArrowRight')).toBe('tasks')
    expect(nextView('tasks', 'ArrowRight')).toBe('agents')
    expect(nextView('agents', 'ArrowRight')).toBe('panel')
    expect(nextView('panel', 'ArrowRight')).toBe('files')
    expect(nextView('files', 'ArrowRight')).toBe('chat')
    expect(nextView('chat', 'ArrowLeft')).toBe('files')
    expect(nextView('tasks', 'ArrowLeft')).toBe('chat')
    expect(nextView('panel', 'ArrowLeft')).toBe('agents')
    expect(nextView('files', 'ArrowLeft')).toBe('panel')
  })

  it('jumps to the first and last tab with Home and End, and ignores other keys', () => {
    expect(nextView('files', 'Home')).toBe('chat')
    expect(nextView('chat', 'End')).toBe('files')
    expect(nextView('tasks', 'a')).toBeNull()
    expect(nextView('chat', 'Enter')).toBeNull()
  })
})

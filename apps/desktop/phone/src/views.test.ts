// The four conversation tabs (phone-redesign T3, S1; pwa-parity S9): Chat |
// Tareas | Agentes | Panel, and the keyboard walk the tablist promises.

import { describe, expect, it } from 'vitest'
import { CHAT_VIEWS, nextView } from './views'

describe('the conversation tab selection', () => {
  it('draws Chat, Tareas, Agentes and Panel in that order', () => {
    expect(CHAT_VIEWS).toEqual(['chat', 'tasks', 'agents', 'panel'])
  })

  it('walks the four tabs with the arrow keys, wrapping around', () => {
    expect(nextView('chat', 'ArrowRight')).toBe('tasks')
    expect(nextView('tasks', 'ArrowRight')).toBe('agents')
    expect(nextView('agents', 'ArrowRight')).toBe('panel')
    expect(nextView('panel', 'ArrowRight')).toBe('chat')
    expect(nextView('chat', 'ArrowLeft')).toBe('panel')
    expect(nextView('tasks', 'ArrowLeft')).toBe('chat')
    expect(nextView('panel', 'ArrowLeft')).toBe('agents')
  })

  it('jumps to the first and last tab with Home and End, and ignores other keys', () => {
    expect(nextView('panel', 'Home')).toBe('chat')
    expect(nextView('chat', 'End')).toBe('panel')
    expect(nextView('tasks', 'a')).toBeNull()
    expect(nextView('chat', 'Enter')).toBeNull()
  })
})

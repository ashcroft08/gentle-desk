// The three conversation tabs (phone-redesign T3, S1): Chat | Tareas | Agentes,
// and the keyboard walk the tablist promises.

import { describe, expect, it } from 'vitest'
import { CHAT_VIEWS, nextView } from './views'

describe('the conversation tab selection', () => {
  it('draws Chat, Tareas and Agentes in that order', () => {
    expect(CHAT_VIEWS).toEqual(['chat', 'tasks', 'agents'])
  })

  it('walks the three tabs with the arrow keys, wrapping around', () => {
    expect(nextView('chat', 'ArrowRight')).toBe('tasks')
    expect(nextView('tasks', 'ArrowRight')).toBe('agents')
    expect(nextView('agents', 'ArrowRight')).toBe('chat')
    expect(nextView('chat', 'ArrowLeft')).toBe('agents')
    expect(nextView('tasks', 'ArrowLeft')).toBe('chat')
  })

  it('jumps to the first and last tab with Home and End, and ignores other keys', () => {
    expect(nextView('agents', 'Home')).toBe('chat')
    expect(nextView('chat', 'End')).toBe('agents')
    expect(nextView('tasks', 'a')).toBeNull()
    expect(nextView('chat', 'Enter')).toBeNull()
  })
})

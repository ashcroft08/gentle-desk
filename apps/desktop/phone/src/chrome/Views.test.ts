// The Chat | Tareas | Agentes | Panel | Archivos | Perfil selector of a chat
// (phone-access S5, phone-redesign T3, pwa-parity S9, S10, S11): one tablist, the
// selected view marked for a screen reader, the task and agent counts beside
// their words, and the keyboard walking the six tabs - what `role=tab` promises.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { agents } from '../../../src/test-support/phone'
import { phoneCopy } from '../copy'
import Views from './Views.svelte'

const ES = phoneCopy('es')
const EN = phoneCopy('en')

const TASKS = agents([], { total: 7, finished: 2 })

afterEach(cleanup)

describe('the view of a chat', () => {
  it('draws Chat, Tareas, Agentes, Panel, Archivos and Perfil with their counts, and marks the one that is drawn', () => {
    render(Views, { view: 'chat', agents: 6, tasks: TASKS, copy: ES, onSelect: () => {} })

    const tabs = screen.getAllByRole('tab')
    expect(tabs.map((tab) => tab.textContent?.trim())).toEqual(['Chat', 'Tareas 2/7', 'Agentes 6', 'Panel', 'Archivos', 'Perfil'])
    expect(tabs[0].getAttribute('aria-selected')).toBe('true')
    expect(tabs[1].getAttribute('aria-selected')).toBe('false')
    expect(screen.getByRole('tablist', { name: 'Vista del chat' })).toBeTruthy()
  })

  it('draws no count on a chat with no tasks or agents', () => {
    render(Views, {
      view: 'chat',
      agents: 0,
      tasks: agents([], { total: 0, finished: 0 }),
      copy: ES,
      onSelect: () => {},
    })

    expect(screen.getAllByRole('tab').map((tab) => tab.textContent?.trim())).toEqual([
      'Chat',
      'Tareas',
      'Agentes',
      'Panel',
      'Archivos',
      'Perfil',
    ])
  })

  it('speaks English for the six tabs', () => {
    render(Views, { view: 'tasks', agents: 6, tasks: TASKS, copy: EN, onSelect: () => {} })

    expect(screen.getAllByRole('tab').map((tab) => tab.textContent?.trim())).toEqual([
      'Chat',
      'Tasks 2/7',
      'Agents 6',
      'Panel',
      'Files',
      'Profile',
    ])
    expect(screen.getByRole('tab', { name: 'Tasks 2/7' }).getAttribute('aria-selected')).toBe(
      'true',
    )
  })

  it('switches the view on a tap', async () => {
    const onSelect = vi.fn()
    render(Views, { view: 'chat', agents: 0, tasks: TASKS, copy: ES, onSelect })

    await fireEvent.click(screen.getByRole('tab', { name: 'Tareas 2/7' }))
    expect(onSelect).toHaveBeenLastCalledWith('tasks')

    await fireEvent.click(screen.getByRole('tab', { name: 'Agentes' }))
    expect(onSelect).toHaveBeenLastCalledWith('agents')

    await fireEvent.click(screen.getByRole('tab', { name: 'Panel' }))
    expect(onSelect).toHaveBeenLastCalledWith('panel')

    await fireEvent.click(screen.getByRole('tab', { name: 'Archivos' }))
    expect(onSelect).toHaveBeenLastCalledWith('files')

    await fireEvent.click(screen.getByRole('tab', { name: 'Perfil' }))
    expect(onSelect).toHaveBeenLastCalledWith('profile')
  })

  it('walks the six tabs with the arrow keys, Home and End', async () => {
    const onSelect = vi.fn()
    render(Views, { view: 'chat', agents: 0, tasks: TASKS, copy: ES, onSelect })
    const [chat, tasks, agentsTab, panel, files, profile] = screen.getAllByRole('tab')

    await fireEvent.keyDown(chat, { key: 'ArrowRight' })
    expect(onSelect).toHaveBeenLastCalledWith('tasks')

    await fireEvent.keyDown(tasks, { key: 'ArrowRight' })
    expect(onSelect).toHaveBeenLastCalledWith('agents')

    await fireEvent.keyDown(agentsTab, { key: 'ArrowRight' })
    expect(onSelect).toHaveBeenLastCalledWith('panel')

    await fireEvent.keyDown(panel, { key: 'ArrowRight' })
    expect(onSelect).toHaveBeenLastCalledWith('files')

    await fireEvent.keyDown(files, { key: 'ArrowRight' })
    expect(onSelect).toHaveBeenLastCalledWith('profile')

    await fireEvent.keyDown(profile, { key: 'ArrowRight' })
    expect(onSelect).toHaveBeenLastCalledWith('chat')

    await fireEvent.keyDown(tasks, { key: 'ArrowLeft' })
    expect(onSelect).toHaveBeenLastCalledWith('chat')

    await fireEvent.keyDown(chat, { key: 'End' })
    expect(onSelect).toHaveBeenLastCalledWith('profile')

    await fireEvent.keyDown(profile, { key: 'Home' })
    expect(onSelect).toHaveBeenLastCalledWith('chat')

    // A key the tablist does not use leaves the view alone.
    onSelect.mockClear()
    await fireEvent.keyDown(chat, { key: 'a' })
    expect(onSelect).not.toHaveBeenCalled()
  })
})

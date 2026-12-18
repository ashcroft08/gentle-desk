// The sidebar header's collapse-all control: one icon button beside the
// New workspace control, named in both languages, dispatching the single intent
// that folds every workspace group (odd/tasks/sidebar-collapse-all.md, S1-S3).
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { handlerArgs, resetTauriMock, viewState } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import SidebarHeader from './SidebarHeader.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
  // Setting the language itself dispatches once; the test counts only the
  // collapse-all intents that follow.
  resetTauriMock()
})

/** The collapse-all intents the bridge received. */
function collapseIntents(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type?: string })
    .filter((intent) => intent.type === 'CollapseAllWorkspaces')
}

describe('the sidebar header collapse-all control', () => {
  it('sends one CollapseAllWorkspaces intent when pressed', async () => {
    render(SidebarHeader)
    const button = screen.getByRole('button', { name: 'Collapse all folders' })

    await fireEvent.click(button)

    expect(handlerArgs('dispatch_intent')).toEqual([
      { intent: { type: 'CollapseAllWorkspaces' } },
    ])
    expect(collapseIntents()).toEqual([{ type: 'CollapseAllWorkspaces' }])
  })

  it('carries the same word as its tooltip and names itself in Spanish', async () => {
    render(SidebarHeader)
    const english = screen.getByRole('button', { name: 'Collapse all folders' })
    expect(english.getAttribute('data-tip')).toBe('Collapse all folders')

    setLanguage('es')
    await tick()

    const spanish = screen.getByRole('button', { name: 'Contraer todas las carpetas' })
    expect(spanish.getAttribute('data-tip')).toBe('Contraer todas las carpetas')
    // The New workspace control still sits beside it, untouched.
    expect(screen.getByRole('button', { name: 'Nuevo espacio de trabajo' })).toBeTruthy()
  })

  it('leaves the view state untouched until Rust answers', async () => {
    const before = viewState()
    render(SidebarHeader)

    await fireEvent.click(screen.getByRole('button', { name: 'Collapse all folders' }))

    // The click dispatches only; folding is Rust's job and arrives on the push.
    expect(collapseIntents()).toHaveLength(1)
    expect(handlerArgs('get_view_state')).toHaveLength(0)
    expect(before.foreground_chat).toBeNull()
  })
})

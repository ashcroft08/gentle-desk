// The new-chat workspace rules (phone-new-chat S1, S2, T3): the shape the read
// must have, the preselect rule and the last used workspace memory. A label is
// always one the app already knows, never a path.

import '../../../src/test-support/dom-env'
import { afterEach, describe, expect, it } from 'vitest'
import {
  LAST_WORKSPACE_KEY,
  preselect,
  readLastWorkspace,
  rememberWorkspace,
  workspacesViewOf,
} from './workspaces'

const A = { id: 'a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'gentle-desk' }
const B = { id: 'b1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'dev · Curriculum' }
const C = { id: 'c1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'Proyecto' }

afterEach(() => window.localStorage.clear())

describe('the workspaces read shape', () => {
  it('accepts the bounded list of opaque ids and labels', () => {
    const view = { total: 2, workspaces: [A, B] }
    expect(workspacesViewOf(view)).toEqual(view)
  })

  it('refuses a body without a numeric total and a workspaces list', () => {
    expect(workspacesViewOf(null)).toBeNull()
    expect(workspacesViewOf({ workspaces: [] })).toBeNull()
    expect(workspacesViewOf({ total: 1 })).toBeNull()
    expect(workspacesViewOf({ total: '1', workspaces: [] })).toBeNull()
    expect(workspacesViewOf({ total: 1, workspaces: 'nope' })).toBeNull()
  })

  it('never accepts a label or id that reads as a path', () => {
    expect(workspacesViewOf({ total: 1, workspaces: [{ id: A.id, label: 'C:/dev/x' }] })).toBeNull()
    expect(workspacesViewOf({ total: 1, workspaces: [{ id: A.id, label: 'a\\b' }] })).toBeNull()
    expect(workspacesViewOf({ total: 1, workspaces: [{ id: A.id, label: '' }] })).toBeNull()
    expect(workspacesViewOf({ total: 1, workspaces: [{ id: 'C:/dev/x', label: 'x' }] })).toBeNull()
    expect(workspacesViewOf({ total: 1, workspaces: [{ id: '', label: 'x' }] })).toBeNull()
  })
})

describe('preselecting a workspace', () => {
  const spaces = [A, B, C]

  it('prefers the chip that is filtering Chats', () => {
    expect(preselect(spaces, B.id, C.id)).toBe(B.id)
  })

  it('falls back to the last used workspace when no chip is on', () => {
    expect(preselect(spaces, null, C.id)).toBe(C.id)
    expect(preselect(spaces, 'unknown', C.id)).toBe(C.id)
  })

  it('falls back to the first workspace, and answers null when there are none', () => {
    expect(preselect(spaces, null, null)).toBe(A.id)
    expect(preselect(spaces, 'unknown', 'unknown')).toBe(A.id)
    expect(preselect([], null, A.id)).toBeNull()
  })
})

describe('the last used workspace', () => {
  it('remembers the opaque id, never a label or a path', () => {
    expect(readLastWorkspace()).toBeNull()
    rememberWorkspace(B.id)
    expect(window.localStorage.getItem(LAST_WORKSPACE_KEY)).toBe(B.id)
    expect(readLastWorkspace()).toBe(B.id)
  })
})

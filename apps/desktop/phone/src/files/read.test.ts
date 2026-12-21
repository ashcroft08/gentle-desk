// The shape guards of the three files reads (pwa-parity S10): a screen never
// draws an answer this build cannot read as data.

import { describe, expect, it } from 'vitest'
import { asFile, asFolders, asTree, fileViewOf, foldersViewOf, treeViewOf } from '../read'

const TREE = { files: ['a.ts', 'docs/guide.md'], truncated: false }
const FILE = { path: 'a.ts', content: 'hola\n', size: 5, truncated: false, binary: false }
const FOLDERS = { path: 'docs', parent: '', folders: ['sub'], truncated: false }

describe('the files tree shape', () => {
  it('accepts the server answer and refuses anything else', () => {
    expect(treeViewOf(TREE)).toEqual(TREE)
    for (const bad of [
      null,
      [],
      { files: 'a.ts', truncated: false },
      { files: [1], truncated: false },
      { files: [''], truncated: false },
      { files: ['a'.repeat(1025)], truncated: false },
      { files: [], truncated: 'false' },
      { files: [] },
    ]) {
      expect(treeViewOf(bad), JSON.stringify(bad)).toBeNull()
    }
  })
})

describe('one file shape', () => {
  it('accepts the server answer and refuses wrong types and shapes', () => {
    expect(fileViewOf(FILE)).toEqual(FILE)
    const binary = { path: 'img.png', content: '', size: 10, truncated: false, binary: true }
    expect(fileViewOf(binary)).toEqual(binary)
    for (const bad of [
      null,
      [],
      { ...FILE, path: '' },
      { ...FILE, path: 'a'.repeat(1025) },
      { ...FILE, content: 3 },
      { ...FILE, content: 'a'.repeat(524289) },
      { ...FILE, size: -1 },
      { ...FILE, size: '5' },
      { ...FILE, truncated: 'no' },
      { ...FILE, binary: 0 },
      { ...binary, content: 'not empty' },
    ]) {
      expect(fileViewOf(bad), JSON.stringify(bad)).toBeNull()
    }
  })
})

describe('the folders listing shape', () => {
  it('accepts the server answer and refuses wrong types and shapes', () => {
    expect(foldersViewOf(FOLDERS)).toEqual(FOLDERS)
    const base = { path: '', parent: null, folders: [], truncated: true }
    expect(foldersViewOf(base)).toEqual(base)
    for (const bad of [
      null,
      [],
      { ...FOLDERS, path: 1 },
      { ...FOLDERS, path: 'a'.repeat(1025) },
      { ...FOLDERS, parent: 3 },
      { ...FOLDERS, parent: 'a'.repeat(1025) },
      { ...FOLDERS, folders: 'sub' },
      { ...FOLDERS, folders: [['sub']] },
      { ...FOLDERS, folders: [''] },
      { ...FOLDERS, truncated: 1 },
    ]) {
      expect(foldersViewOf(bad), JSON.stringify(bad)).toBeNull()
    }
  })
})

describe('the typed read results', () => {
  it('keeps a failed read and turns a bad shape into a refusal', () => {
    const failed = { ok: false as const, failure: 'network' as const }
    expect(asTree(failed)).toEqual(failed)
    expect(asFile(failed)).toEqual(failed)
    expect(asFolders(failed)).toEqual(failed)
    expect(asTree({ ok: true, data: { files: 'nope' } })).toEqual({
      ok: false,
      failure: 'refused',
    })
    expect(asFile({ ok: true, data: null })).toEqual({ ok: false, failure: 'refused' })
    expect(asFolders({ ok: true, data: [] })).toEqual({ ok: false, failure: 'refused' })
    expect(asTree({ ok: true, data: TREE })).toEqual({ ok: true, data: TREE })
    expect(asFile({ ok: true, data: FILE })).toEqual({ ok: true, data: FILE })
    expect(asFolders({ ok: true, data: FOLDERS })).toEqual({ ok: true, data: FOLDERS })
  })
})

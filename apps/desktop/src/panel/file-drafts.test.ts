import { beforeEach, describe, expect, it } from 'vitest'
import {
  MAX_DRAFT_CHARS,
  MAX_DRAFT_ENTRIES,
  clearDrafts,
  draftKey,
  draftOf,
  dropDraft,
  keepDraft,
} from './file-drafts'

beforeEach(() => {
  clearDrafts()
})

describe('the file drafts store', () => {
  it('keeps a draft by folder and path until it is dropped or cleared', () => {
    const key = draftKey('folder', 'src/app.ts')
    expect(draftOf(key)).toBeUndefined()
    keepDraft(key, 'mine\n')
    expect(draftOf(key)).toBe('mine\n')
    expect(draftOf(draftKey('folder', 'other.ts'))).toBeUndefined()
    dropDraft(key)
    expect(draftOf(key)).toBeUndefined()
    keepDraft(key, 'again\n')
    clearDrafts()
    expect(draftOf(key)).toBeUndefined()
  })

  it('evicts the oldest drafts past the entry bound and keeps the newest', () => {
    for (let index = 0; index < MAX_DRAFT_ENTRIES; index += 1) {
      keepDraft(`k${index}`, `text ${index}`)
    }
    keepDraft('extra', 'extra text')
    expect(draftOf('k0')).toBeUndefined()
    expect(draftOf('k1')).toBe('text 1')
    expect(draftOf('extra')).toBe('extra text')
    expect(draftOf(`k${MAX_DRAFT_ENTRIES - 1}`)).toBe(`text ${MAX_DRAFT_ENTRIES - 1}`)
  })

  it('touches a draft on read so recent drafts survive eviction', () => {
    for (let index = 0; index < MAX_DRAFT_ENTRIES; index += 1) {
      keepDraft(`k${index}`, `text ${index}`)
    }
    expect(draftOf('k0')).toBe('text 0')
    keepDraft('extra', 'extra text')
    expect(draftOf('k1')).toBeUndefined()
    expect(draftOf('k0')).toBe('text 0')
  })

  it('evicts the oldest drafts until the total char cap fits', () => {
    const half = Math.floor(MAX_DRAFT_CHARS / 2)
    const bigA = 'a'.repeat(half)
    const bigB = 'b'.repeat(half + 10)
    keepDraft('a', bigA)
    keepDraft('b', bigB)
    expect(draftOf('a')).toBeUndefined()
    expect(draftOf('b')).toBe(bigB)
    const bigC = 'c'.repeat(half + 10)
    keepDraft('c', bigC)
    expect(draftOf('b')).toBeUndefined()
    expect(draftOf('c')).toBe(bigC)
  })

  it('keeps the newest draft even when it alone exceeds the char cap', () => {
    keepDraft('old', 'old text')
    const huge = 'x'.repeat(MAX_DRAFT_CHARS + 1)
    keepDraft('huge', huge)
    expect(draftOf('old')).toBeUndefined()
    expect(draftOf('huge')).toBe(huge)
  })
})

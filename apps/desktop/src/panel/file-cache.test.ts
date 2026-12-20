import { describe, expect, it } from 'vitest'
import type { WorkspaceFileView, WorkspaceMediaView } from '../contract/bindings'
import {
  FILE_CACHE_MAX_CHARS,
  FILE_CACHE_MAX_ENTRIES,
  createFileCache,
  fileCacheCost,
  fileCacheKey,
  newFileCacheEntry,
} from './file-cache'

function entry(content: string, mediaUrl: string | null = null): ReturnType<typeof newFileCacheEntry> {
  const file: WorkspaceFileView = {
    path: 'note.txt',
    content,
    size: content.length,
    truncated: false,
    binary: false,
  }
  const media: WorkspaceMediaView | null =
    mediaUrl === null ? null : { path: 'logo.png', mime: 'image/png', url: mediaUrl, size: 5 }
  return newFileCacheEntry(file, media, null, '\n')
}

describe('the bounded file cache', () => {
  it('keys a file by folder and path without collisions', () => {
    expect(fileCacheKey('folder', 'src/app.ts')).toBe(fileCacheKey('folder', 'src/app.ts'))
    expect(fileCacheKey('folder', 'src/app.ts')).not.toBe(fileCacheKey('folder', 'src/other.ts'))
    expect(fileCacheKey('folder', 'src/app.ts')).not.toBe(fileCacheKey('other', 'src/app.ts'))
    expect(fileCacheKey('f', 'a/b')).not.toBe(fileCacheKey('f/a', 'b'))
  })

  it('starts a new entry at the preview mode with empty scroll and find state', () => {
    const first = entry('one')
    const second = entry('two')
    expect(first.mode).toBe('preview')
    expect(first.scrollTop).toBe(0)
    expect(first.editorScrollTop).toBe(0)
    expect(first.find).toEqual({ open: false, query: '', index: 0 })
    first.find.query = 'changed'
    expect(second.find.query).toBe('')
  })

  it('evicts the least recently used entry past the entry bound', () => {
    const cache = createFileCache(2, 1000)
    cache.set('a', entry('one'))
    cache.set('b', entry('two'))
    expect(cache.get('a')?.file.content).toBe('one')
    cache.set('c', entry('three'))
    expect(cache.has('a')).toBe(true)
    expect(cache.has('b')).toBe(false)
    expect(cache.has('c')).toBe(true)
    expect(cache.size).toBe(2)
  })

  it('does not touch the order when peeking', () => {
    const cache = createFileCache(2, 1000)
    cache.set('a', entry('one'))
    cache.set('b', entry('two'))
    expect(cache.peek('a')?.file.content).toBe('one')
    cache.set('c', entry('three'))
    expect(cache.has('a')).toBe(false)
    expect(cache.has('b')).toBe(true)
  })

  it('evicts oldest entries until the total char cap fits', () => {
    const cache = createFileCache(5, 10)
    cache.set('a', entry('aaaa'))
    cache.set('b', entry('bbbb'))
    cache.set('c', entry('cccc'))
    expect(cache.totalChars).toBe(8)
    expect(cache.has('a')).toBe(false)
    expect(cache.has('b')).toBe(true)
    expect(cache.has('c')).toBe(true)
    cache.set('d', entry('dd'))
    expect(cache.totalChars).toBe(10)
    cache.set('e', entry('eee'))
    expect(cache.has('b')).toBe(false)
    expect(cache.totalChars).toBe(9)
  })

  it('counts media metadata in the cost and skips entries that cannot fit', () => {
    expect(fileCacheCost(entry('abcd', 'http://m/1'))).toBe(4 + 'http://m/1'.length)
    const cache = createFileCache(3, 5)
    cache.set('ok', entry('12345'))
    expect(cache.set('huge', entry('123456'))).toBe(false)
    expect(cache.has('huge')).toBe(false)
    expect(cache.has('ok')).toBe(true)
  })

  it('evicts and clears explicitly, and re-setting a key updates its cost and recency', () => {
    const cache = createFileCache(2, 1000)
    cache.set('a', entry('one'))
    cache.set('b', entry('two'))
    cache.evict('a')
    expect(cache.has('a')).toBe(false)
    expect(cache.size).toBe(1)
    cache.set('c', entry('three'))
    cache.clear()
    expect(cache.size).toBe(0)
    expect(cache.totalChars).toBe(0)

    const bounded = createFileCache(2, 5)
    bounded.set('a', entry('aaaa'))
    bounded.set('b', entry('bbbb'))
    bounded.set('a', entry('a'))
    expect(bounded.totalChars).toBe(5)
    bounded.set('c', entry('cccc'))
    expect(bounded.has('b')).toBe(false)
    expect(bounded.has('a')).toBe(true)
    expect(bounded.has('c')).toBe(true)
  })

  it('bounds the default cache by its count and char constants', () => {
    expect(FILE_CACHE_MAX_ENTRIES).toBeGreaterThanOrEqual(5)
    expect(FILE_CACHE_MAX_CHARS).toBeGreaterThanOrEqual(4 * 1024 * 1024)
    const cache = createFileCache()
    for (let index = 0; index <= FILE_CACHE_MAX_ENTRIES; index += 1) {
      cache.set(`k${index}`, entry(`content ${index}`))
    }
    expect(cache.size).toBe(FILE_CACHE_MAX_ENTRIES)
    expect(cache.has('k0')).toBe(false)
    expect(cache.has(`k${FILE_CACHE_MAX_ENTRIES}`)).toBe(true)
  })
})

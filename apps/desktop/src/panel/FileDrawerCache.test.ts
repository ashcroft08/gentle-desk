// The file drawer's per-tab cache: revisited tabs come from a bounded LRU
// without rereading disk or flashing loading, keeping mode, scroll and find
// state while drafts win over cached disk text.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { deferred, handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import FileDrawer from './FileDrawer.svelte'
import { clearDrafts, draftKey, draftOf } from './file-drafts'
import { clearFileCache } from './file-cache'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = 'C:\\Users\\josep\\dev\\gentle-desk'

function file(over: Record<string, unknown> = {}) {
  return {
    path: 'a.txt',
    content: 'a content\n',
    size: 10,
    truncated: false,
    binary: false,
    ...over,
  }
}

function fileHandler(contents: Record<string, string>) {
  setHandler('workspace_file', (args) => {
    const path = String(args.path)
    return file({ path, content: contents[path] ?? `${path} content\n` })
  })
}

function drawer(path: string, tabs = ['a.txt', 'b.txt'], over: Record<string, unknown> = {}) {
  return {
    folder: FOLDER,
    path,
    line: null,
    tabs: tabs.map((name) => ({ path: name, line: null })),
    onClose: () => {},
    onSelectTab: () => {},
    onCloseTab: () => {},
    ...over,
  }
}

beforeEach(() => {
  resetTauriMock()
  clearDrafts()
  clearFileCache()
  setLanguage('en')
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe('the bounded per-tab file cache', () => {
  it('serves a revisited tab from cache without re-reading disk or flashing loading', async () => {
    fileHandler({ 'a.txt': 'alpha body\n', 'b.txt': 'beta body\n' })
    const props = drawer('a.txt')
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('alpha body\n'))
    expect(handlerArgs('workspace_file')).toHaveLength(1)

    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('beta body\n'))
    expect(handlerArgs('workspace_file')).toHaveLength(2)

    await rerender({ ...props, path: 'a.txt' })
    expect(container.querySelector('.fd-fileState')).toBeNull()
    expect(container.querySelector('.fd-text')?.textContent).toBe('alpha body\n')
    expect(handlerArgs('workspace_file')).toHaveLength(2)
  })

  it('restores the editor mode and scroll position of a revisited tab', async () => {
    fileHandler({ 'a.txt': 'alpha beta\nbeta gamma\n', 'b.txt': 'other one\n' })
    const props = drawer('a.txt')
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-text')).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    box.scrollTop = 240
    await fireEvent.scroll(box)

    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('other one\n'))
    expect(screen.getByRole('button', { name: 'Edit' }).getAttribute('aria-pressed')).toBe('false')

    await rerender({ ...props, path: 'a.txt' })
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Edit' }).getAttribute('aria-pressed')).toBe('true'),
    )
    const restored = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    expect(restored.value).toBe('alpha beta\nbeta gamma\n')
    await waitFor(() => expect(restored.scrollTop).toBe(240))
    expect(handlerArgs('workspace_file')).toHaveLength(2)
  })

  it('restores the plain preview scroll position of a revisited tab', async () => {
    fileHandler({ 'a.txt': 'alpha content\n', 'b.txt': 'beta content\n' })
    const props = drawer('a.txt')
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-scroll')).toBeTruthy())
    const scroll = container.querySelector('.fd-scroll') as HTMLElement
    scroll.scrollTop = 175
    await fireEvent.scroll(scroll)

    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('beta content\n'))
    await rerender({ ...props, path: 'a.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('alpha content\n'))
    await waitFor(() => expect(container.querySelector('.fd-scroll')?.scrollTop).toBe(175))
    expect(handlerArgs('workspace_file')).toHaveLength(2)
  })

  it('recomputes restored find matches against an edited draft', async () => {
    fileHandler({ 'a.txt': 'alpha beta\nbeta gamma\n', 'b.txt': 'other one\n' })
    const props = drawer('a.txt')
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-text')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'alpha beta\nbeta gamma\nbeta delta\n' } })
    await fireEvent.keyDown(window, { key: 'f', ctrlKey: true })
    const find = await screen.findByRole('searchbox', { name: 'Find in file' })
    await fireEvent.input(find, { target: { value: 'beta' } })
    await waitFor(() => expect(container.querySelector('.fd-find-count')?.textContent).toBe('1 of 3'))
    await fireEvent.click(screen.getByRole('button', { name: 'Next match' }))
    await waitFor(() => expect(container.querySelector('.fd-find-count')?.textContent).toBe('2 of 3'))

    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('other one\n'))
    await rerender({ ...props, path: 'a.txt' })
    const restored = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    expect(restored.value).toBe('alpha beta\nbeta gamma\nbeta delta\n')
    const restoredFind = (await screen.findByRole('searchbox', { name: 'Find in file' })) as HTMLInputElement
    expect(restoredFind.value).toBe('beta')
    await waitFor(() => expect(container.querySelector('.fd-find-count')?.textContent).toBe('2 of 3'))
    expect(handlerArgs('workspace_file')).toHaveLength(2)
  })

  it('keeps a dirty draft over cached disk content on return and discards back to the cached base', async () => {
    fileHandler({ 'a.txt': 'disk a\n', 'b.txt': 'disk b\n' })
    const props = drawer('a.txt')
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('disk a\n'))
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'draft a\n' } })

    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('disk b\n'))
    await rerender({ ...props, path: 'a.txt' })
    const restored = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    expect(restored.value).toBe('draft a\n')
    expect(draftOf(draftKey(FOLDER, 'a.txt'))).toBe('draft a\n')
    await fireEvent.click(screen.getByRole('button', { name: 'Discard' }))
    expect(restored.value).toBe('disk a\n')
    expect(draftOf(draftKey(FOLDER, 'a.txt'))).toBeUndefined()
    expect(handlerArgs('workspace_file')).toHaveLength(2)
  })

  it('invalidates every cached tab when refreshToken bumps and rereads on revisit', async () => {
    let version = 1
    setHandler('workspace_file', (args) => {
      const path = String(args.path)
      return file({ path, content: `${path} v${version}\n` })
    })
    const props = drawer('a.txt')
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('a.txt v1\n'))
    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('b.txt v1\n'))
    await rerender({ ...props, path: 'a.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('a.txt v1\n'))
    expect(handlerArgs('workspace_file')).toHaveLength(2)

    version = 2
    await rerender({ ...props, path: 'a.txt', refreshToken: 1 })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('a.txt v2\n'))
    expect(handlerArgs('workspace_file')).toHaveLength(3)

    await rerender({ ...props, path: 'b.txt', refreshToken: 1 })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('b.txt v2\n'))
    expect(handlerArgs('workspace_file')).toHaveLength(4)
  })

  it('updates the cached entry after a save so revisiting the saved tab does not reread', async () => {
    fileHandler({ 'a.txt': 'old a\n', 'b.txt': 'disk b\n' })
    setHandler('workspace_write_file', (args) => ({ path: String(args.path), size: 8 }))
    const onSaved = vi.fn()
    const props = drawer('a.txt', ['a.txt', 'b.txt'], { onSaved })
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('old a\n'))
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'saved a\n' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }))
    await waitFor(() => expect(container.querySelector('.fd-ed-status')?.textContent).toBe('Saved'))
    expect(onSaved).toHaveBeenCalledTimes(1)

    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('disk b\n'))
    await rerender({ ...props, path: 'a.txt' })
    const restored = (await screen.findByLabelText('Editing a.txt')) as HTMLTextAreaElement
    expect(restored.value).toBe('saved a\n')
    expect(handlerArgs('workspace_file')).toHaveLength(2)
  })

  it('evicts a closed tab so reopening it rereads, and clears cache on unmount', async () => {
    const reads = new Map<string, number>()
    setHandler('workspace_file', (args) => {
      const path = String(args.path)
      const count = (reads.get(path) ?? 0) + 1
      reads.set(path, count)
      return file({ path, content: `${path} read ${count}\n` })
    })
    const props = drawer('a.txt', ['a.txt', 'b.txt'])
    const { container, rerender, unmount } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('a.txt read 1\n'))
    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('b.txt read 1\n'))

    await rerender({ ...props, path: 'b.txt', tabs: [{ path: 'b.txt', line: null }] })
    await rerender({ ...props, path: 'a.txt', tabs: [{ path: 'b.txt', line: null }, { path: 'a.txt', line: null }] })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('a.txt read 2\n'))
    expect(reads.get('a.txt')).toBe(2)

    unmount()
    const second = render(FileDrawer, { props: drawer('a.txt', ['a.txt']) })
    await waitFor(() => expect(second.container.querySelector('.fd-text')?.textContent).toBe('a.txt read 3\n'))
    expect(reads.get('a.txt')).toBe(3)
  })

  it('caches media metadata so revisiting an image avoids the media read', async () => {
    setHandler('workspace_file', (args) =>
      file({
        path: String(args.path),
        content: String(args.path).endsWith('.png') ? '' : 'text body\n',
        binary: String(args.path).endsWith('.png'),
      }),
    )
    setHandler('workspace_media', () => ({
      path: 'docs/logo.png',
      mime: 'image/png',
      url: 'http://gentle-media.localhost/cached',
      size: 5,
    }))
    const props = drawer('docs/logo.png', ['docs/logo.png', 'src/app.ts'])
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('img.fd-img')).toBeTruthy())
    expect(handlerArgs('workspace_media')).toHaveLength(1)

    await rerender({ ...props, path: 'src/app.ts' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('text body\n'))
    await rerender({ ...props, path: 'docs/logo.png' })
    await waitFor(() => expect(container.querySelector('img.fd-img')).toBeTruthy())
    expect(handlerArgs('workspace_media')).toHaveLength(1)
    expect(
      handlerArgs('workspace_file').filter((args) => args.path === 'docs/logo.png'),
    ).toHaveLength(1)
  })

  it('keeps the target line rule and selection working on cached markdown content', async () => {
    fileHandler({ 'docs/readme.md': '# One\nline two\nline three\n', 'src/app.ts': 'app body\n' })
    const base = {
      folder: FOLDER,
      onClose: () => {},
      onSelectTab: () => {},
      onCloseTab: () => {},
      tabs: [
        { path: 'docs/readme.md', line: 2 },
        { path: 'src/app.ts', line: null },
      ],
    }
    const { container, rerender } = render(FileDrawer, {
      props: { ...base, path: 'docs/readme.md', line: 2 },
    })
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Split' }).getAttribute('aria-pressed')).toBe('true'),
    )
    const first = screen.getByLabelText('Editing readme.md') as HTMLTextAreaElement
    await waitFor(() => expect(first.value.slice(first.selectionStart, first.selectionEnd)).toBe('line two'))

    await rerender({ ...base, path: 'src/app.ts', line: null })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('app body\n'))
    await rerender({ ...base, path: 'docs/readme.md', line: 2 })
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Split' }).getAttribute('aria-pressed')).toBe('true'),
    )
    const restored = screen.getByLabelText('Editing readme.md') as HTMLTextAreaElement
    await waitFor(() => expect(restored.value.slice(restored.selectionStart, restored.selectionEnd)).toBe('line two'))
    expect(handlerArgs('workspace_file')).toHaveLength(2)
  })

  it('resets find state when a tab is reopened after eviction', async () => {
    fileHandler({ 'a.txt': 'alpha beta\n', 'b.txt': 'disk b\n' })
    const props = drawer('a.txt')
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('alpha beta\n'))
    await fireEvent.keyDown(window, { key: 'f', ctrlKey: true })
    const find = await screen.findByRole('searchbox', { name: 'Find in file' })
    await fireEvent.input(find, { target: { value: 'beta' } })
    await waitFor(() => expect(container.querySelector('.fd-find-count')?.textContent).toBe('1 of 1'))

    await rerender({
      ...props,
      path: 'b.txt',
      tabs: [{ path: 'b.txt', line: null }],
    })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('disk b\n'))
    await rerender({
      ...props,
      path: 'a.txt',
      tabs: [{ path: 'b.txt', line: null }, { path: 'a.txt', line: null }],
    })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('alpha beta\n'))
    expect(screen.queryByRole('searchbox', { name: 'Find in file' })).toBeNull()
    expect(handlerArgs('workspace_file')).toHaveLength(3)
  })

  it('applies the target line split rule when a cached preview tab returns to a line target', async () => {
    fileHandler({ 'docs/readme.md': '# One\nline two\nline three\n', 'src/app.ts': 'app body\n' })
    const base = {
      folder: FOLDER,
      onClose: () => {},
      onSelectTab: () => {},
      onCloseTab: () => {},
      tabs: [
        { path: 'docs/readme.md', line: null },
        { path: 'src/app.ts', line: null },
      ],
    }
    const { container, rerender } = render(FileDrawer, {
      props: { ...base, path: 'docs/readme.md', line: null },
    })
    await waitFor(() => expect(container.querySelector('.fd-doc .md h1')?.textContent).toBe('One'))
    expect(screen.getByRole('button', { name: 'Preview' }).getAttribute('aria-pressed')).toBe('true')

    await rerender({ ...base, path: 'src/app.ts', line: null })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('app body\n'))
    await rerender({ ...base, path: 'docs/readme.md', line: 2 })
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Split' }).getAttribute('aria-pressed')).toBe('true'),
    )
    const box = screen.getByLabelText('Editing readme.md') as HTMLTextAreaElement
    await waitFor(() => expect(box.value.slice(box.selectionStart, box.selectionEnd)).toBe('line two'))
    expect(handlerArgs('workspace_file')).toHaveLength(2)
  })

  it('joins a pending read for the same file and drops a stale result', async () => {
    const pending = deferred<ReturnType<typeof file>>()
    let reads = 0
    setHandler('workspace_file', (args) => {
      const path = String(args.path)
      if (path === 'a.txt') {
        reads += 1
        return pending.promise
      }
      return file({ path, content: 'b body\n' })
    })
    const props = drawer('a.txt')
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(reads).toBe(1))
    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('b body\n'))
    await rerender({ ...props, path: 'a.txt' })
    expect(reads).toBe(1)
    expect(handlerArgs('workspace_file')).toHaveLength(2)

    pending.resolve(file({ path: 'a.txt', content: 'a resolved\n' }))
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('a resolved\n'))

    const stale = deferred<ReturnType<typeof file>>()
    let staleReads = 0
    setHandler('workspace_file', (args) => {
      const path = String(args.path)
      if (path === 'c.txt') {
        staleReads += 1
        return stale.promise
      }
      return file({ path, content: 'd body\n' })
    })
    await rerender({ ...drawer('c.txt', ['c.txt', 'd.txt']), path: 'c.txt' })
    await waitFor(() => expect(staleReads).toBe(1))
    await rerender({ ...drawer('c.txt', ['c.txt', 'd.txt']), path: 'd.txt' })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toBe('d body\n'))
    stale.resolve(file({ path: 'c.txt', content: 'c late\n' }))
    await new Promise((resolve) => setTimeout(resolve, 10))
    expect(container.querySelector('.fd-text')?.textContent).toBe('d body\n')
  })
})

// The file editor's large-file highlighting guard: large buffers skip token
// highlighting but keep the plain escaped overlay in sync with typing; small
// files keep their syntax colors.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import { MAX_HIGHLIGHT } from './syntax'
import FileDrawer from './FileDrawer.svelte'
import { clearDrafts } from './file-drafts'
import { clearFileCache } from './file-cache'

const highlightSpy = vi.hoisted(() => ({ lengths: [] as number[] }))

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('./syntax', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./syntax')>()
  return {
    ...actual,
    highlightToHtml: (text: string, language: Parameters<typeof actual.highlightToHtml>[1]) => {
      highlightSpy.lengths.push(text.length)
      return actual.highlightToHtml(text, language)
    },
  }
})

const FOLDER = 'C:\\Users\\josep\\dev\\gentle-desk'

function file(content: string, path = 'src/big.ts') {
  return { path, content, size: content.length, truncated: false, binary: false }
}

beforeEach(() => {
  resetTauriMock()
  clearDrafts()
  clearFileCache()
  highlightSpy.lengths.length = 0
  setLanguage('en')
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe('the editor highlighting threshold', () => {
  it('skips syntax tokenization for a large file while keeping typed text visible', async () => {
    const large = `${'const value = 42\n'.repeat(Math.ceil((MAX_HIGHLIGHT + 1000) / 16))}<script>safe()</script>\n`
    setHandler('workspace_file', () => file(large))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/big.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing big.ts') as HTMLTextAreaElement
    await waitFor(() => expect(container.querySelector('.fd-ed-highlight')?.textContent).toBe(`${large}\n`))
    expect(box.value).toBe(large)
    expect(container.querySelector('.fd-ed-highlight .tok-kw')).toBeNull()
    expect(container.querySelector('.fd-ed-highlight .tok-num')).toBeNull()
    expect(container.querySelector('.fd-ed-highlight script')).toBeNull()
    expect(highlightSpy.lengths).toEqual([])

    const updated = `${large}const extra = 7\n`
    await fireEvent.input(box, { target: { value: updated } })
    await waitFor(() =>
      expect(container.querySelector('.fd-ed-highlight')?.textContent).toBe(`${updated}\n`),
    )
    expect(box.value).toBe(updated)
    expect(container.querySelector('.fd-ed-highlight .tok-kw')).toBeNull()
    expect(highlightSpy.lengths).toEqual([])
  })

  it('keeps syntax colors for a small file', async () => {
    setHandler('workspace_file', () => file('const total = 42\n', 'src/small.ts'))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/small.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    await waitFor(() =>
      expect(container.querySelector('.fd-ed-highlight .tok-kw')?.textContent).toBe('const'),
    )
    expect(container.querySelector('.fd-ed-highlight .tok-num')?.textContent).toBe('42')
    expect(highlightSpy.lengths.length).toBeGreaterThan(0)
  })
})

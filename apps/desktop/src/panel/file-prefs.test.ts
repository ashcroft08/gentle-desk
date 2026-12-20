// The Files / Editor preferences applied to the drawer (settings-improvements
// T2): the default markdown view, the editor font/tab/wrap, the large-file
// threshold, and the preserved line-target split rule.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import type { EditorPrefsView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { clearFileCache } from './file-cache'
import { clearDrafts } from './file-drafts'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { DEFAULT_EDITOR_PREFS } from '../settings/prefs'
import FileDrawer from './FileDrawer.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = 'C:\\work'
const MARKDOWN = '# Title\nbody\n'

function file(content: string, path = 'a.md') {
  return { path, content, size: content.length, truncated: false, binary: false }
}

function drawing(over: Partial<EditorPrefsView> = {}, line: number | null = null) {
  return render(FileDrawer, {
    props: {
      folder: FOLDER,
      path: 'a.md',
      line,
      onClose: () => {},
      editorPrefs: { ...DEFAULT_EDITOR_PREFS, ...over },
    },
  })
}

beforeEach(() => {
  resetTauriMock()
  clearDrafts()
  clearFileCache()
  setLanguage('en')
})

afterEach(cleanup)

describe('the editor preferences in the file drawer', () => {
  it('opens a fresh markdown file in the default edit view', async () => {
    setHandler('workspace_file', () => file(MARKDOWN))
    const { container } = drawing({ markdown_view: 'edit', font_size: 16, tab_size: 4 })

    const box = (await screen.findByLabelText('Editing a.md')) as HTMLTextAreaElement
    expect(box.value).toBe(MARKDOWN)
    const editor = container.querySelector('.fd-editor')
    expect(editor?.getAttribute('style')).toContain('--ed-font-size: 16px')
    expect(editor?.getAttribute('style')).toContain('--ed-tab-size: 4')
  })

  it('opens a fresh markdown file in split when the default says split', async () => {
    setHandler('workspace_file', () => file(MARKDOWN))
    const { container } = drawing({ markdown_view: 'split' })
    await waitFor(() => expect(container.querySelector('.fd-split')).toBeTruthy())
  })

  it('still upgrades a preview to split when a target line is asked for', async () => {
    setHandler('workspace_file', () => file(MARKDOWN))
    const { container } = drawing({ markdown_view: 'preview' }, 2)
    await waitFor(() => expect(container.querySelector('.fd-split')).toBeTruthy())
  })

  it('inserts the configured number of spaces on Tab', async () => {
    setHandler('workspace_file', () => file('x\n'))
    drawing({ markdown_view: 'edit', tab_size: 4 })
    const box = (await screen.findByLabelText('Editing a.md')) as HTMLTextAreaElement

    box.selectionStart = box.selectionEnd = 0
    await fireEvent.keyDown(box, { key: 'Tab' })

    await waitFor(() => expect(box.value).toBe('    x\n'))
  })

  it('wraps the textarea and its highlight overlay together', async () => {
    setHandler('workspace_file', () => file('const a = 1\n'))
    const { container } = drawing({ markdown_view: 'edit', word_wrap: true })
    const box = (await screen.findByLabelText('Editing a.md')) as HTMLTextAreaElement

    expect(box.getAttribute('wrap')).toBe('soft')
    expect(box.classList.contains('wrap')).toBe(true)
    expect(container.querySelector('.fd-ed-highlight')?.classList.contains('wrap')).toBe(true)
  })

  it('skips syntax colors above the configured threshold', async () => {
    const large = 'const value = 42\n'.repeat(2500)
    setHandler('workspace_file', () => file(large, 'big.ts'))
    render(FileDrawer, {
      props: {
        folder: FOLDER,
        path: 'big.ts',
        onClose: () => {},
        editorPrefs: { ...DEFAULT_EDITOR_PREFS, markdown_view: 'edit', highlight_limit_kb: 32 },
      },
    })
    await fireEvent.click(await screen.findByRole('button', { name: 'Edit' }))
    const box = (await screen.findByLabelText('Editing big.ts')) as HTMLTextAreaElement
    await waitFor(() => expect(box.value).toBe(large))
    const highlight = document.querySelector('.fd-ed-highlight')
    expect(highlight?.querySelector('.tok-kw')).toBeNull()
  })
})

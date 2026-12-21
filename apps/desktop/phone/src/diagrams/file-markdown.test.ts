import '../../../src/test-support/dom-env'
import { cleanup, render } from '@testing-library/svelte'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { filesCopy } from '../files/copy'
import FileViewer from '../files/FileViewer.svelte'
import type { Read } from '../read'
import { clearDiagramCache } from './cache'

vi.mock('../../../src/diagrams/DiagramBlock.svelte', async () => {
  const phone = await import('./DiagramBlock.svelte')
  return { default: phone.default }
})

let calls: { url: string; init?: RequestInit }[] = []

beforeEach(() => {
  clearDiagramCache()
  document.documentElement.dataset.theme = 'light'
  document.documentElement.lang = 'en'
  calls = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, init })
    return {
      ok: true,
      status: 200,
      json: async () => ({ ok: true, svg: '<svg class="drawn"><title>state</title></svg>' }),
    } as Response
  })
})

afterEach(() => {
  cleanup()
  clearDiagramCache()
  delete document.documentElement.dataset.theme
  document.documentElement.lang = ''
  vi.unstubAllGlobals()
})

it('draws a d2 fence opened from the markdown file viewer', async () => {
  const source = 'client -> server: hola "ñ"'
  const content = `\`\`\`d2\n${source}\n\`\`\``
  const read: Read<unknown> = async () => ({
    ok: true,
    data: {
      path: 'docs/diagram.md',
      content,
      size: content.length,
      truncated: false,
      binary: false,
    },
  })
  const view = render(FileViewer, {
    workspace: 'ws',
    path: 'docs/diagram.md',
    copy: filesCopy('en'),
    read,
    onBack: () => {},
  })
  await vi.waitFor(() => expect(calls).toHaveLength(1))
  expect(calls[0].url).toBe('api/diagram')
  expect(calls[0].init?.method).toBe('POST')
  expect(JSON.parse(calls[0].init?.body as string)).toEqual({ source, theme: 'light' })
  await vi.waitFor(() => expect(view.container.querySelector('.pwa-dg-svg svg')).not.toBeNull())
  expect(view.container.querySelector('.drawn title')?.textContent).toBe('state')
})

// A d2 fence in a phone chat row (pwa-parity S12, T14): the markdown pipeline
// emits the desktop's d2 marker and Markdown.svelte hands the source to the
// phone diagram card (in the phone build the vite alias resolves this import to
// phone/src/diagrams/DiagramBlock.svelte; the test maps the same module).

import '../../../src/test-support/dom-env'
import { cleanup, render } from '@testing-library/svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { message } from '../../../src/test-support/phone'
import { clearDiagramCache } from './cache'
import Row from '../screens/Row.svelte'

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

describe('a d2 fence in a phone chat row', () => {
  it('reaches the phone diagram card and draws the SVG the computer answered', async () => {
    const source = 'client -> server: hola "ñ"'
    const text = `\`\`\`d2\n${source}\n\`\`\``
    const view = render(Row, { item: message('d2-row-1', 'Assistant', text) })

    await vi.waitFor(() => expect(calls).toHaveLength(1))
    expect(calls[0].url).toBe('api/diagram')
    expect(calls[0].init?.method).toBe('POST')
    expect(JSON.parse(calls[0].init?.body as string)).toEqual({ source, theme: 'light' })

    await vi.waitFor(() => expect(view.container.querySelector('.pwa-dg-svg svg')).not.toBeNull())
    expect(view.container.querySelector('.drawn')).not.toBeNull()
    expect(view.container.querySelector('.drawn title')?.textContent).toBe('state')
  })
})

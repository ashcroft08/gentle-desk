import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import FileDrawer from './FileDrawer.svelte'
import { clearDrafts } from './file-drafts'
import { canEditFile } from './file-modes'
import { fetchOfficeBytes, MAX_OFFICE_FETCH_BYTES } from './office-load'
import { zipStored } from '../test-support/office-fixture'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = 'C:\\Users\\josep\\dev\\gentle-desk'

function view(over: Record<string, unknown> = {}) {
  return { path: 'a.txt', content: 'x', size: 1, truncated: false, binary: false, ...over }
}

function partial(body: Uint8Array, range: string) {
  return {
    ok: true,
    status: 206,
    headers: { get: (name: string) => (name === 'Content-Range' ? range : null) },
    arrayBuffer: async () => body.buffer.slice(body.byteOffset, body.byteOffset + body.byteLength),
  } as unknown as Response
}

beforeEach(() => {
  resetTauriMock()
  clearDrafts()
})
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

describe('office preview regressions', () => {
  it('never offers the text editor for legacy office paths', () => {
    for (const path of ['docs/old.doc', 'docs/old.xls', 'docs/old.ppt', 'docs/old.odt']) {
      expect(canEditFile(path, view({ path })), path).toBe(false)
    }
  })

  it('shows the fallback card for non-binary legacy office files', async () => {
    for (const path of ['docs/old.doc', 'docs/old.xls', 'docs/old.ppt']) {
      resetTauriMock()
      setHandler('workspace_file', () => view({ path, content: 'legacy text\n', size: 12 }))
      setHandler('open_path', () => null)
      const { container } = render(FileDrawer, {
        props: { folder: FOLDER, path, onClose: () => {} },
      })
      await waitFor(() => expect(container.querySelector('.of-fallback')).toBeTruthy())
      expect(screen.queryByRole('button', { name: 'Edit' })).toBeNull()
      await fireEvent.click(screen.getByRole('button', { name: 'Open with system app' }))
      await waitFor(() =>
        expect(handlerArgs('open_path').at(-1)).toEqual({ path, folder: FOLDER }),
      )
      cleanup()
    }
  })

  it('renders an XLSX with duplicate sheet names without throwing', async () => {
    const ns = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'
    const rns = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
    const relns = 'http://schemas.openxmlformats.org/package/2006/relationships'
    const workbook = `<?xml version="1.0"?><workbook xmlns="${ns}" xmlns:r="${rns}"><sheets><sheet name="Same" sheetId="1" r:id="rId1"/><sheet name="Same" sheetId="2" r:id="rId2"/></sheets></workbook>`
    const rels = `<?xml version="1.0"?><Relationships xmlns="${relns}"><Relationship Id="rId1" Type="${rns}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="${rns}/worksheet" Target="worksheets/sheet2.xml"/></Relationships>`
    const sheet = (value: string) =>
      `<?xml version="1.0"?><worksheet xmlns="${ns}"><sheetData><row r="1"><c r="A1"><v>${value}</v></c></row></sheetData></worksheet>`
    const book = zipStored([
      { name: 'xl/workbook.xml', text: workbook },
      { name: 'xl/_rels/workbook.xml.rels', text: rels },
      { name: 'xl/worksheets/sheet1.xml', text: sheet('one') },
      { name: 'xl/worksheets/sheet2.xml', text: sheet('two') },
    ])
    setHandler('workspace_file', () => view({ path: 'docs/dup.xlsx', content: '', binary: true }))
    setHandler('workspace_media', () => ({
      path: 'docs/dup.xlsx',
      mime: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
      url: 'http://gentle-media.localhost/m1',
      size: 10,
    }))
    vi.stubGlobal('fetch', vi.fn(async () => ({ ok: true, status: 200, arrayBuffer: async () => book })))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/dup.xlsx', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelectorAll('.of-sheet')).toHaveLength(2))
  })

  it('assembles a document that arrives in 206 Partial Content chunks', async () => {
    const bytes = new Uint8Array([1, 2, 3, 4, 5, 6])
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(partial(bytes.slice(0, 3), 'bytes 0-2/6'))
      .mockResolvedValueOnce(partial(bytes.slice(3), 'bytes 3-5/6'))
    vi.stubGlobal('fetch', fetchMock)
    const out = new Uint8Array(await fetchOfficeBytes('http://gentle-media.localhost/m9'))
    expect(Array.from(out)).toEqual([1, 2, 3, 4, 5, 6])
    expect(fetchMock.mock.calls[0]).toEqual(['http://gentle-media.localhost/m9'])
    expect(fetchMock.mock.calls[1]).toEqual([
      'http://gentle-media.localhost/m9',
      { headers: { Range: 'bytes=3-' } },
    ])
  })
})

function reply(
  status: number,
  body: Uint8Array,
  headers: Record<string, string> = {},
  ok = status >= 200 && status < 300,
) {
  return {
    ok,
    status,
    headers: { get: (name: string) => headers[name] ?? null },
    arrayBuffer: async () =>
      body.buffer.slice(body.byteOffset, body.byteOffset + body.byteLength),
  } as unknown as Response
}

describe('fetchOfficeBytes edge cases', () => {
  it('returns a small 200 response unchanged without a Range request', async () => {
    const fetchMock = vi.fn().mockResolvedValueOnce(reply(200, new Uint8Array([9, 8, 7])))
    vi.stubGlobal('fetch', fetchMock)
    const out = new Uint8Array(await fetchOfficeBytes('http://gentle-media.localhost/x'))
    expect(Array.from(out)).toEqual([9, 8, 7])
    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(fetchMock).toHaveBeenCalledWith('http://gentle-media.localhost/x')
  })

  it('assembles three uneven 206 chunks at the right offsets', async () => {
    const bytes = new Uint8Array([1, 2, 3, 4, 5])
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(reply(206, bytes.slice(0, 2), { 'Content-Range': 'bytes 0-1/5' }))
      .mockResolvedValueOnce(reply(206, bytes.slice(2, 3), { 'Content-Range': 'bytes 2-2/5' }))
      .mockResolvedValueOnce(reply(206, bytes.slice(3), { 'Content-Range': 'bytes 3-4/5' }))
    vi.stubGlobal('fetch', fetchMock)
    const out = new Uint8Array(await fetchOfficeBytes('http://gentle-media.localhost/x'))
    expect(Array.from(out)).toEqual([1, 2, 3, 4, 5])
    expect(fetchMock.mock.calls.map((call) => call[1])).toEqual([
      undefined,
      { headers: { Range: 'bytes=2-' } },
      { headers: { Range: 'bytes=3-' } },
    ])
  })

  it('rejects a 206 that does not start at the expected offset', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(reply(206, new Uint8Array([1, 2]), { 'Content-Range': 'bytes 1-2/5' }))
    vi.stubGlobal('fetch', fetchMock)
    await expect(fetchOfficeBytes('http://gentle-media.localhost/x')).rejects.toThrow(
      'Malformed partial document response',
    )
    expect(fetchMock).toHaveBeenCalledTimes(1)
  })

  it('rejects missing Content-Range, wrong chunk length, and size above the cap', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValueOnce(reply(206, new Uint8Array([1]), {})))
    await expect(fetchOfficeBytes('http://gentle-media.localhost/x')).rejects.toThrow(
      'Malformed partial document response',
    )
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValueOnce(reply(206, new Uint8Array([1]), { 'Content-Range': 'bytes 0-1/5' })),
    )
    await expect(fetchOfficeBytes('http://gentle-media.localhost/x')).rejects.toThrow(
      'Partial document chunk has the wrong size',
    )
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValueOnce(
          reply(206, new Uint8Array([1, 2, 3]), {
            'Content-Range': `bytes 0-2/${MAX_OFFICE_FETCH_BYTES + 1}`,
          }),
        ),
    )
    await expect(fetchOfficeBytes('http://gentle-media.localhost/x')).rejects.toThrow(
      'file is too large to preview',
    )
  })
})

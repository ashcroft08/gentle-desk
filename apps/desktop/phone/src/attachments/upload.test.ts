// The phone's upload client (phone-attachments T4, S3-S5): relative POSTs with
// the server's exact bodies, per-item progress while the bytes travel, the typed
// refusals it folds, and api/upload/remove.

import { afterEach, describe, expect, it, vi } from 'vitest'
import { UPLOAD_REMOVE_URL, UPLOAD_URL } from '../api'
import {
  blobToBase64,
  encodeBase64,
  removeAttachment,
  uploadAttachment,
  uploadFailureOf,
} from './upload'

afterEach(() => vi.unstubAllGlobals())

interface FakeXhr {
  method: string
  url: string
  headers: Record<string, string>
  body: string | null
  status: number
  responseText: string
  upload: { onprogress: ((event: ProgressEvent) => void) | null }
  onload: (() => void) | null
  onerror: (() => void) | null
  onabort: (() => void) | null
  open(method: string, url: string): void
  setRequestHeader(name: string, value: string): void
  send(body: string): void
}

let last: FakeXhr | null = null

function fakeXhr(status = 200, responseText = '{"id":"att-1","kind":"image"}'): void {
  last = null
  const xhr: FakeXhr = {
    method: '',
    url: '',
    headers: {},
    body: null,
    status,
    responseText,
    upload: { onprogress: null },
    onload: null,
    onerror: null,
    onabort: null,
    open(method, url) {
      xhr.method = method
      xhr.url = url
    },
    setRequestHeader(name, value) {
      xhr.headers[name] = value
    },
    send(body) {
      xhr.body = body
    },
  }
  vi.stubGlobal('XMLHttpRequest', function FakeXhrConstructor() {
    last = xhr
    return xhr
  })
}

async function sent(): Promise<FakeXhr> {
  await vi.waitFor(() => expect(last).not.toBeNull())
  return last as FakeXhr
}

describe('the upload bodies and endpoints', () => {
  it('names the two upload routes relatively', () => {
    expect(UPLOAD_URL).toBe('api/upload')
    expect(UPLOAD_REMOVE_URL).toBe('api/upload/remove')
  })

  it('encodes the decoded bytes as strict standard base64 without a data URL', async () => {
    expect(encodeBase64(new Uint8Array([104, 105]))).toBe('aGk=')
    expect(await blobToBase64(new Blob([new Uint8Array([104, 105])]))).toBe('aGk=')
  })

  it('posts one item as JSON to api/upload and reports upload progress', async () => {
    fakeXhr()
    const progress = vi.fn()
    const task = {
      chat: 'chat-one',
      kind: 'document' as const,
      name: 'error-login.pdf',
      blob: new Blob([new Uint8Array([37, 80, 68, 70])]),
    }

    const pending = uploadAttachment(task, progress)
    const xhr = await sent()
    expect(xhr.method).toBe('POST')
    expect(xhr.url).toBe('api/upload')
    expect(xhr.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(JSON.parse(xhr.body ?? '')).toEqual({
      chat: 'chat-one',
      kind: 'document',
      name: 'error-login.pdf',
      data: 'JVBERg==',
    })

    xhr.upload.onprogress?.({ lengthComputable: true, loaded: 3, total: 4 } as ProgressEvent)
    expect(progress).toHaveBeenLastCalledWith(75)
    xhr.onload?.()
    await expect(pending).resolves.toEqual({ ok: true, id: 'att-1' })
  })

  it('folds refused statuses into the typed warnings', async () => {
    fakeXhr(409, 'too many')
    const pending = uploadAttachment(
      { chat: 'c', kind: 'image', name: 'a.jpg', blob: new Blob(['x']) },
      () => {},
    )
    const xhr = await sent()
    xhr.onload?.()
    await expect(pending).resolves.toEqual({ ok: false, failure: 'count', status: 409 })

    expect(uploadFailureOf(413)).toBe('size')
    expect(uploadFailureOf(409)).toBe('count')
    expect(uploadFailureOf(400)).toBe('upload')
    expect(uploadFailureOf(507)).toBe('upload')
    expect(uploadFailureOf(503)).toBe('upload')
  })

  it('reads a missing id or bad body as a refusal, and a dropped connection as network', async () => {
    fakeXhr(200, '{"kind":"image"}')
    const pending = uploadAttachment(
      { chat: 'c', kind: 'image', name: 'a.jpg', blob: new Blob(['x']) },
      () => {},
    )
    const xhr = await sent()
    xhr.onload?.()
    await expect(pending).resolves.toEqual({ ok: false, failure: 'upload', status: 200 })

    fakeXhr()
    const dropped = uploadAttachment(
      { chat: 'c', kind: 'image', name: 'a.jpg', blob: new Blob(['x']) },
      () => {},
    )
    const failed = await sent()
    failed.onerror?.()
    await expect(dropped).resolves.toEqual({ ok: false, failure: 'network', status: null })
  })
})

describe('removing a pending attachment', () => {
  it('posts the chat and the server id to api/upload/remove', async () => {
    const calls: { url: string; init: RequestInit }[] = []
    vi.stubGlobal('fetch', async (url: string, init: RequestInit) => {
      calls.push({ url, init })
      return { ok: true, status: 200 } as Response
    })

    await expect(removeAttachment('chat-one', 'att-9')).resolves.toBe(true)
    expect(calls[0].url).toBe('api/upload/remove')
    expect(calls[0].init.method).toBe('POST')
    expect(calls[0].init.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(calls[0].init.body).toBe('{"chat":"chat-one","id":"att-9"}')
  })

  it('answers false on a refusal or a dropped connection, never throwing', async () => {
    vi.stubGlobal('fetch', async () => ({ ok: false, status: 404 }) as Response)
    await expect(removeAttachment('chat-one', 'att-9')).resolves.toBe(false)
    vi.stubGlobal('fetch', async () => {
      throw new TypeError('Failed to fetch')
    })
    await expect(removeAttachment('chat-one', 'att-9')).resolves.toBe(false)
  })
})

// The attachment queue's preview lifecycle (phone-polish T6, S9): the downscaled
// JPEG becomes an object URL shown by the strip, revoked when the row is removed
// and when the owner unmounts (dispose).

import { afterEach, describe, expect, it, vi } from 'vitest'
import { downscaleImage } from './downscale'
import { createAttachments } from './queue.svelte'
import type { UploadFn } from './upload'

vi.mock('./downscale', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./downscale')>()
  return { ...actual, downscaleImage: vi.fn(async (file: Blob) => file) }
})

afterEach(() => {
  vi.unstubAllGlobals()
  vi.mocked(downscaleImage).mockClear()
})

function photo(name = 'foto.png'): File {
  return new File([new Uint8Array([1, 2, 3])], name, { type: 'image/png' })
}

const upload: UploadFn = async (_task, onProgress) => {
  onProgress(100)
  return { ok: true, id: 'att-1' }
}

async function settle(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0))
}

describe('the attachment preview lifecycle', () => {
  it('gives a downscaled photo a preview URL and keeps the bytes for upload', async () => {
    const revoke = vi.fn()
    vi.stubGlobal('URL', { createObjectURL: vi.fn(() => 'blob:foto'), revokeObjectURL: revoke })
    const attachments = createAttachments({ chat: () => 'chat-one', upload })

    attachments.add('image', [photo()])
    await settle()

    expect(attachments.items).toHaveLength(1)
    expect(attachments.items[0].previewUrl).toBe('blob:foto')
    expect(attachments.items[0].name).toBe('foto.jpg')
    attachments.remove(attachments.items[0])
    expect(revoke).toHaveBeenCalledWith('blob:foto')
  })

  it('revokes the preview URL on dispose (unmount)', async () => {
    const revoke = vi.fn()
    vi.stubGlobal('URL', { createObjectURL: vi.fn(() => 'blob:foto-2'), revokeObjectURL: revoke })
    const attachments = createAttachments({ chat: () => 'chat-one', upload })

    attachments.add('image', [photo()])
    await settle()

    attachments.dispose()
    expect(revoke).toHaveBeenCalledWith('blob:foto-2')
  })

  it('ignores a repeated removal of an item already gone, revoking and asking once', async () => {
    const revoke = vi.fn()
    const remove = vi.fn(async () => true)
    vi.stubGlobal('URL', { createObjectURL: vi.fn(() => 'blob:foto-3'), revokeObjectURL: revoke })
    const attachments = createAttachments({ chat: () => 'chat-one', upload, remove })

    attachments.add('image', [photo()])
    await settle()
    const item = attachments.items[0]
    attachments.remove(item)
    attachments.remove(item)

    expect(revoke).toHaveBeenCalledTimes(1)
    expect(remove).toHaveBeenCalledTimes(1)
  })
})

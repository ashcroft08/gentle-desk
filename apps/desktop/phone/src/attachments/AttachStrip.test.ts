// The attachment strip's thumbnails (phone-polish T6, S9): an image row draws the
// downscaled JPEG as an <img> preview with its src, while a document row keeps its
// name and size and draws no image at all.

import '../../../src/test-support/dom-env'
import { cleanup, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it } from 'vitest'
import { attachmentCopy } from './copy'
import AttachStrip from './AttachStrip.svelte'
import type { AttachmentItem } from './queue.svelte'

const COPY = attachmentCopy('es')

function item(over: Partial<AttachmentItem> = {}): AttachmentItem {
  return {
    key: 1,
    kind: 'image',
    name: 'foto.jpg',
    size: 1024,
    status: 'done',
    progress: 100,
    problem: null,
    serverId: 'att-1',
    chat: 'chat-one',
    previewUrl: null,
    ...over,
  }
}

afterEach(cleanup)

describe('attachment strip previews (T6, S9)', () => {
  it('renders an <img> preview with its src for an image, keeping label and remove', () => {
    const { container } = render(AttachStrip, {
      items: [item({ previewUrl: 'blob:miniatura-1' })],
      copy: COPY,
      onRemove: () => {},
    })

    const img = container.querySelector('.pwa-thumb img') as HTMLImageElement | null
    expect(img).not.toBeNull()
    expect(img?.getAttribute('src')).toBe('blob:miniatura-1')
    expect(screen.getByText(COPY.photo(1))).toBeTruthy()
    expect(screen.getByRole('button', { name: COPY.remove(COPY.photo(1)) })).toBeTruthy()
  })

  it('renders no <img> for a document and keeps its name and size', () => {
    const { container } = render(AttachStrip, {
      items: [
        item({ key: 2, kind: 'document', name: 'nota.pdf', size: 420 * 1024, previewUrl: 'blob:no' }),
      ],
      copy: COPY,
      onRemove: () => {},
    })

    expect(container.querySelector('img')).toBeNull()
    expect(screen.getByText('nota.pdf')).toBeTruthy()
    expect(screen.getByText('420 KB')).toBeTruthy()
    expect(screen.getByRole('button', { name: COPY.remove('nota.pdf') })).toBeTruthy()
  })

  it('renders no <img> while an image has no preview yet', () => {
    const { container } = render(AttachStrip, {
      items: [item({ previewUrl: null })],
      copy: COPY,
      onRemove: () => {},
    })

    expect(container.querySelector('img')).toBeNull()
    expect(screen.getByText(COPY.photo(1))).toBeTruthy()
  })
})

import '../test-support/dom-env'
import { describe, expect, it, vi } from 'vitest'
import { resolveDocImage, resolveDocumentImages } from './markdown-document'

describe('resolving a document image', () => {
  it('resolves relative paths against the markdown file directory inside the workspace', () => {
    expect(resolveDocImage('docs/guide.md', 'assets/pic.png')).toEqual({
      kind: 'local',
      path: 'docs/assets/pic.png',
    })
    expect(resolveDocImage('docs/guide.md', '../pic.png')).toEqual({ kind: 'local', path: 'pic.png' })
    expect(resolveDocImage('README.md', 'apps/icon.png')).toEqual({
      kind: 'local',
      path: 'apps/icon.png',
    })
    expect(resolveDocImage('README.md', '/assets/pic.png')).toEqual({
      kind: 'local',
      path: 'assets/pic.png',
    })
    expect(resolveDocImage('docs/guide.md', 'my%20pic.png')).toEqual({
      kind: 'local',
      path: 'docs/my pic.png',
    })
    expect(resolveDocImage('docs/guide.md', 'pic.png?v=2#top')).toEqual({
      kind: 'local',
      path: 'docs/pic.png',
    })
  })

  it('keeps data images and sends escapes, remote urls and empty srcs to alt text', () => {
    expect(resolveDocImage('README.md', 'data:image/png;base64,AAAA')).toEqual({ kind: 'data' })
    expect(resolveDocImage('README.md', 'https://img.shields.io/x.svg')).toEqual({ kind: 'alt' })
    expect(resolveDocImage('README.md', '//cdn.example.com/x.png')).toEqual({ kind: 'alt' })
    expect(resolveDocImage('docs/guide.md', '../../outside.png')).toEqual({ kind: 'alt' })
    expect(resolveDocImage('README.md', '')).toEqual({ kind: 'alt' })
  })

  it('swaps local images for their loaded url and leaves remote or failed ones as alt text', async () => {
    const html =
      '<p><img src="local.png" alt="Local"><img src="https://example.com/x.png" alt="Remote"><img src="../../escape.png" alt="Escaped"><img src="data:image/png;base64,AAAA" alt="Inline"></p>'
    const load = vi.fn(async (path: string) => `http://gentle-media.localhost/${path}`)
    const resolved = await resolveDocumentImages(html, 'docs/guide.md', load)

    expect(load).toHaveBeenCalledTimes(1)
    expect(load).toHaveBeenCalledWith('docs/local.png')
    expect(resolved).toContain('src="http://gentle-media.localhost/docs/local.png"')
    expect(resolved).toContain('alt="Local"')
    expect(resolved).toContain('loading="lazy"')
    expect(resolved).not.toContain('example.com')
    expect(resolved).toContain('RemoteEscaped')
    expect(resolved).not.toContain('escape.png')
    expect(resolved).toContain('src="data:image/png;base64,AAAA"')

    const refused = await resolveDocumentImages(
      '<p><img src="missing.png" alt="Missing"></p>',
      'README.md',
      async () => null,
    )
    expect(refused).not.toContain('<img')
    expect(refused).toContain('Missing')
  })
})

// D2 fences in drawn markdown and the diagram viewer (odd/tasks/diagram-tool.md,
// S1, S3, S5): a ```d2 fence becomes a marker that never passes through the HTML
// sanitizer, Markdown renders it through DiagramBlock, the inline card opens the
// large modal viewer, and a compiler error is drawn beside the source.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { setLanguage } from '../i18n/language.svelte'

vi.mock('@d2lang/d2', () => ({
  D2: class {
    async renderSVG(source: string): Promise<string> {
      if (source.includes('broken')) throw new Error('parse error at line 1')
      return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50"><rect width="100" height="50" /></svg>'
    }
  },
}))

import { clearDiagramCache } from './d2'
import { d2FenceSource, diagramMarker, splitMarkdown, viewBoxSize } from './marker'
import Markdown from '../thread/Markdown.svelte'
import { createMarkdownCache } from '../thread/markdown'

const cache = createMarkdownCache()

beforeEach(() => {
  setLanguage('en')
  // A fresh cache per test: the shared module cache would hide the marker path.
  clearDiagramCache()
})

afterEach(cleanup)

function renderReply(text: string): HTMLElement {
  return render(Markdown, { props: { html: cache.htmlFor(`m-${text}`, text) } }).container
}

describe('the d2 fence reader', () => {
  it('recognises top-level d2 fences in both fence styles and nothing else', () => {
    expect(d2FenceSource('```d2\na -> b\n```')).toBe('a -> b')
    expect(d2FenceSource('~~~d2 title="x"\nb -> c\n~~~')).toBe('b -> c')
    expect(d2FenceSource('```ts\nconst x = 1\n```')).toBeNull()
    expect(d2FenceSource('```d2\na -> b')).toBeNull()
    expect(d2FenceSource('some prose\n```d2\na -> b\n```')).toBeNull()
    // A longer closing fence closes the block (CommonMark), no stray mark leaks.
    expect(d2FenceSource('```d2\na -> b\n````')).toBe('a -> b')
    expect(d2FenceSource('```d2\na -> b\n```\nmore')).toBeNull()
  })

  it('encodes and decodes a marker, leaving malformed markers as html', () => {
    const marker = diagramMarker('a -> b\n"é"')
    expect(splitMarkdown(`<p>hi</p>${marker}<p>bye</p>`)).toEqual([
      { kind: 'html', html: '<p>hi</p>', key: 'h0' },
      { kind: 'd2', source: 'a -> b\n"é"', key: 'd0' },
      { kind: 'html', html: '<p>bye</p>', key: 'h1' },
    ])
    expect(splitMarkdown('<!--gentle-d2:***-->')).toEqual([
      { kind: 'html', html: '<!--gentle-d2:***-->', key: 'h0' },
    ])
  })

  it('reads the natural size from the svg viewBox', () => {
    expect(viewBoxSize('<svg viewBox="0 0 340 120"></svg>')).toEqual({ width: 340, height: 120 })
    expect(viewBoxSize('<svg></svg>')).toBeNull()
  })
})

describe('d2 blocks in a reply', () => {
  it('renders a d2 fence as a diagram card and keeps other code fences as code', async () => {
    const container = renderReply('```d2\na -> b\n```\n\n```ts\nconst x = 1\n```')

    await waitFor(() => expect(container.querySelector('.dg-open svg')).not.toBeNull())
    expect(container.querySelector('.dg-tag')?.textContent).toBe('D2')
    expect(container.querySelector('pre code')?.textContent).toBe('const x = 1\n')
  })

  it('drops a marker comment a model writes as literal markdown', () => {
    const forged =
      '<!--gentle-d2:' + btoa('<img src=x onerror=alert(1)>') + '-->'

    expect(cache.htmlFor('m-forged', forged)).not.toContain('<!--gentle-d2:')
    expect(cache.htmlFor('m-forged-2', forged)).not.toContain('<img')
  })

  it('does not let a d2 fence reach the sanitizer as raw html', () => {
    const html = cache.htmlFor('m-x', '```d2\na -> b\n```')

    expect(html).toContain('<!--gentle-d2:')
    expect(html).not.toContain('<pre>')
    expect(html).not.toContain('a -&gt; b')
  })

  it('opens the large viewer from the inline card with pan/zoom controls and export', async () => {
    const container = renderReply('```d2\na -> b\n```')
    await waitFor(() => expect(container.querySelector('.dg-btn')).not.toBeNull())
    const expand = container.querySelector('.dg-btn') as HTMLElement

    await fireEvent.click(expand)
    const dialog = await screen.findByRole('dialog', { name: 'Diagram' })
    expect(dialog.classList.contains('diagram-wide')).toBe(true)
    expect(screen.getByRole('button', { name: 'Zoom in' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Zoom out' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Fit' })).toBeTruthy()
    expect(screen.getByRole('button', { name: '100%' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Download SVG' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Download PNG' })).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Copy source' })).toBeTruthy()
    expect(dialog.querySelector('.dg-viewport svg')).not.toBeNull()

    // Zooming changes the stage transform, and the viewer closes with its control.
    const stage = dialog.querySelector('.dg-stage') as HTMLElement
    const before = stage.getAttribute('style')
    await fireEvent.click(screen.getByRole('button', { name: 'Zoom in' }))
    expect(stage.getAttribute('style')).not.toBe(before)
    await fireEvent.click(screen.getByRole('button', { name: 'Close' }))
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  })

  it('draws a compiler error beside the source instead of a card', async () => {
    const container = renderReply('```d2\nbroken -> x\n```')

    await waitFor(() => expect(container.querySelector('.dg-error')).not.toBeNull())
    expect(container.querySelector('.dg-msg')?.textContent).toBe(
      'The diagram could not be rendered.',
    )
    expect(container.querySelector('.dg-src code')?.textContent).toBe('broken -> x')
    expect(container.querySelector('.dg-open')).toBeNull()
  })
})

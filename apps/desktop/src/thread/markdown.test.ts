// The incremental render (T5, Design notes: the spike re-parsed the whole growing
// document per delta and burned 5.3 CPU s per 10 s). What these tests count is
// the COST: how many top-level blocks one streamed delta renders. A finished
// block must never be rendered again, so a streamed reply costs one render per
// delta plus one per block, never one per delta times blocks.

import { describe, expect, it } from 'vitest'
import { createMarkdownCache, renderMarkdownDocument, type BlockRender } from './markdown'

const LONG_A = Array.from({ length: 40 }, (_, i) => `alpha${i}`).join(' ')
const LONG_B = Array.from({ length: 40 }, (_, i) => `beta${i}`).join(' ')

/** A ~730-character reply with every block kind the sanitizer allows. */
const FINAL = [
  '# Title',
  'First paragraph with **bold** and `inline code`.',
  '- one\n- two',
  '> quoted',
  '```ts\nconst x = 1\n```',
  '| a | b |\n| - | - |\n| 1 | 2 |',
  LONG_A,
  LONG_B,
  'Last paragraph.',
].join('\n\n')

/** Every block but the last: each of these must be rendered at most twice. */
const FINISHED_BLOCKS = [
  '# Title',
  'First paragraph with **bold** and `inline code`.',
  '- one\n- two',
  '> quoted',
  '```ts\nconst x = 1\n```',
  '| a | b |\n| - | - |\n| 1 | 2 |',
  LONG_A,
  LONG_B,
]

/** How many pushes the whole reply arrives in: the deltas the bound is about. */
const DELTAS = 200

type Cache = ReturnType<typeof createMarkdownCache>

/** Streams `text` into `cache` the way the bridge does: one growing prefix per push. */
function stream(cache: Cache, id: string, text: string): number {
  const step = Math.max(1, Math.floor(text.length / DELTAS))
  let pushes = 0
  for (let end = step; end < text.length; end += step) {
    cache.htmlFor(id, text.slice(0, end))
    pushes += 1
  }
  cache.htmlFor(id, text)
  return pushes + 1
}

function countingCache(): { cache: Cache; rendersOf: (raw: string) => number } {
  const counts = new Map<string, number>()
  const render: BlockRender = (raw) => {
    counts.set(raw, (counts.get(raw) ?? 0) + 1)
    return `<div>${raw.length}</div>`
  }
  return { cache: createMarkdownCache(render), rendersOf: (raw) => counts.get(raw) ?? 0 }
}

describe('incremental markdown', () => {
  it('never renders a finished block again while the reply keeps growing', () => {
    const { cache, rendersOf } = countingCache()
    // Far enough in that two blocks are finished and a third is still open.
    const prefix = '# Title\n\nfirst paragraph\n\nsecond paragraph grows'
    cache.htmlFor('m1', prefix)
    const title = rendersOf('# Title')
    const first = rendersOf('first paragraph')
    expect(title).toBe(1)
    expect(first).toBe(1)

    const rest = '\n\n' + Array.from({ length: 60 }, (_, i) => `more ${i}`).join('\n\n')
    for (let end = 3; end <= rest.length; end += 3) cache.htmlFor('m1', prefix + rest.slice(0, end))
    cache.htmlFor('m1', prefix + rest)

    // Sixty more blocks and ~400 more deltas later: the two finished blocks
    // have not been rendered a second time.
    expect(rendersOf('# Title')).toBe(title)
    expect(rendersOf('first paragraph')).toBe(first)
  })

  it('costs one render of the open block per delta, plus one per block', () => {
    const { cache, rendersOf } = countingCache()
    const pushes = stream(cache, 'm1', FINAL)

    // A block is rendered while it grows at the tail, and once more when it
    // finishes; never again. A whole-document render would cost
    // `pushes * blocks` instead of `pushes + blocks`.
    expect(pushes).toBeGreaterThanOrEqual(DELTAS)
    for (const raw of FINISHED_BLOCKS) expect(rendersOf(raw)).toBeLessThanOrEqual(2)
    expect(cache.stats().renders).toBeLessThanOrEqual(pushes + FINISHED_BLOCKS.length)
  })

  it('never re-renders the finished prefix, however long the reply grows', () => {
    const { cache } = countingCache()
    const text = Array.from({ length: 20 }, (_, i) => `paragraph ${i}`).join('\n\n')
    const pushes = stream(cache, 'm1', text)

    expect(pushes).toBeGreaterThan(100)
    expect(cache.stats().renders).toBeLessThanOrEqual(pushes + 19)
  })

  it('ends with the same html a fresh render of the whole text gives', () => {
    const streamed = createMarkdownCache()
    stream(streamed, 'm1', FINAL)
    const fresh = createMarkdownCache()

    const html = streamed.htmlFor('m1', FINAL)
    expect(html).toBe(fresh.htmlFor('m2', FINAL))
    expect(html).toContain('<h1>Title</h1>')
    expect(html).toContain('<ul>')
  })

  it('drops the cache of a message whose text is not an extension (message_end resync)', () => {
    const cache = createMarkdownCache()
    expect(cache.htmlFor('m1', '# Draft\n\nhalf a reply')).toContain('Draft')

    const resynced = cache.htmlFor('m1', '# Final\n\n## Second\n\nthe authoritative reply')
    expect(resynced).toContain('Final')
    expect(resynced).not.toContain('Draft')
    expect(resynced).not.toContain('half a reply')
    expect(cache.stats().resyncs).toBe(1)
  })

  it('forgets the messages that left the fifty-message window', () => {
    const { cache, rendersOf } = countingCache()
    cache.htmlFor('gone', 'a paragraph')
    expect(rendersOf('a paragraph')).toBe(1)

    cache.retain(['kept'])
    cache.htmlFor('gone', 'a paragraph')
    expect(rendersOf('a paragraph')).toBe(2)
  })

  it('keeps the html of a message that stayed in the window', () => {
    const { cache, rendersOf } = countingCache()
    const first = cache.htmlFor('kept', 'a paragraph')
    cache.retain(['kept'])
    expect(cache.htmlFor('kept', 'a paragraph')).toBe(first)
    expect(rendersOf('a paragraph')).toBe(1)
  })
})

describe('fenced code blocks in the thread markdown', () => {
  it('turns a fence into a code marker that never carries raw html through the sanitizer', () => {
    const html = createMarkdownCache().htmlFor('m-code', '```ts\nconst x = <b>1</b>\n```')

    expect(html).toMatch(/^<!--gentle-code:[A-Za-z0-9+/=]+-->$/)
    expect(html).not.toContain('<pre')
    expect(html).not.toContain('<b>')
  })

  it('keeps an open fence as a code block while it streams', () => {
    const cache = createMarkdownCache()
    const partial = 'Intro\n\n```ts\nconst x = 1'
    const open = cache.htmlFor('m', partial)

    expect(open).toContain('Intro')
    expect(open).toContain('<!--gentle-code:')

    const full = 'Intro\n\n```ts\nconst x = 1\n```'
    expect(cache.htmlFor('m', full)).toBe(createMarkdownCache().htmlFor('fresh', full))
  })

  it('leaves an indented code block to the existing markdown renderer', () => {
    const html = createMarkdownCache().htmlFor('m-indent', '    const x = 1')

    expect(html).toContain('<pre><code>')
    expect(html).toContain('const x = 1')
  })

  it('drops a code marker comment a model writes as literal markdown', () => {
    const forged =
      '<!--gentle-code:' +
      btoa(JSON.stringify({ lang: 'ts', code: '<img src=x onerror=alert(1)>' })) +
      '-->'
    const html = createMarkdownCache().htmlFor('m-forged-code', forged)

    expect(html).not.toContain('<!--gentle-code:')
    expect(html).not.toContain('<img')
  })
})

describe('a markdown file previewed in the drawer', () => {
  it('renders every block through the document sanitizer and keeps d2 fences as markers', () => {
    const html = renderMarkdownDocument(
      '# Title\n\n<script>alert(1)</script>\n\n- one\n- two\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n```d2\na -> b\n```\n',
    )
    expect(html).toContain('<h1>Title</h1>')
    expect(html).toContain('<li>one</li>')
    expect(html).toContain('<table>')
    expect(html).not.toContain('<script')
    expect(html).toMatch(/<!--gentle-d2:[A-Za-z0-9+/=]+-->$/)
    expect(html).not.toContain('<pre><code')
  })

  it('keeps a README centered hero and image tags but drops scripts and event handlers', () => {
    const html = renderMarkdownDocument(
      '<div align="center">\n<img src="icons/rose.png" alt="Rose" width="96">\n</div>\n\n![Local](docs/logo.png)\n\n<img src="x" onerror="alert(1)" style="color:red">\n',
    )
    expect(html).toContain('align="center"')
    expect(html).toContain('src="icons/rose.png"')
    expect(html).toContain('alt="Rose"')
    expect(html).toContain('width="96"')
    expect(html).toContain('src="docs/logo.png"')
    expect(html).not.toContain('onerror')
    expect(html).not.toContain('style=')
  })
})

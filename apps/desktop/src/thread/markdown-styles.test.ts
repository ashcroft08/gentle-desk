// A reply must never push the reading column past `--chat-max`. The maintainer,
// looking at an agent thread whose cells carried JSON and long URLs: «en agentes
// las tablas se desbordan?» - the table grew to the window's right edge and the
// whole thread got a horizontal scrollbar. The chat and the agent thread draw the
// SAME `.md` html (`thread/Markdown.svelte`, reused by `helpers/
// HelperThreadItem.svelte`), so these rules are pinned ONCE, as TEXT, the way
// `chat/chrome-styles.test.ts` pins its own: jsdom lays nothing out, and what a
// reply DRAWS is pinned next door (`markdown.test.ts`).

import { describe, expect, it } from 'vitest'
import { APP_CSS } from '../styles/sheet'
import { createMarkdownCache } from './markdown'

/** The sheet with every comment gone: a rule's body is declarations alone. */
const SHEET = APP_CSS.replace(/\/\*[\s\S]*?\*\//g, '')

/**
 * Every body the sheet gives `selector`, taken together. "Every" matters: a
 * selector may be named once in a margin group (`.md p, .md table { ... }`) and
 * once on its own, and a pinned rule can live in either.
 */
function declarations(selector: string): string {
  const pattern = selector
    .trim()
    .split(/\s+/)
    .map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
    .join('\\s+')
  const bodies = Array.from(
    SHEET.matchAll(new RegExp(`^[ \\t]*${pattern}\\s*\\{([^}]*)\\}`, 'gmu')),
    (match) => match[1],
  )

  return bodies.join('\n')
}

describe('a drawn reply fits the reading column', () => {
  // The maintainer's screenshot: a cell holding one long JSON payload and a
  // second holding one long path. `anywhere` and not `break-word`, because only
  // `anywhere` also shrinks the MIN-content width a table cell is sized from.
  it('breaks a long token inside a table cell instead of widening the table', () => {
    expect(declarations('.md th, .md td')).toContain('overflow-wrap: anywhere')
  })

  // Inline code is where those tokens live, and paragraphs carry the long URLs.
  // The reply's whole box states the wrap, so every block inherits it: a cell, a
  // paragraph, a list item, a heading and a link all break in their own box.
  it('breaks the long tokens wherever the reply draws text', () => {
    expect(declarations('.md')).toContain('overflow-wrap: anywhere')
  })

  // The net under the wrap: a table that still cannot fit (a colspan of
  // unbreakable cells) scrolls INSIDE its own frame, never by widening the thread.
  it('scrolls a table that still cannot fit inside its own frame', () => {
    const table = declarations('.md table')

    expect(table).toContain('display: block')
    expect(table).toContain('max-width: 100%')
    expect(table).toContain('overflow-x: auto')
  })

  // What `display: block` must NOT take away: the collapsed borders the cells
  // draw, and the shrink-to-fit width that keeps a two-row table hugging its
  // cells instead of spanning the whole column.
  it('keeps the table collapsed, its cells drawn as they were, and as narrow as they ask', () => {
    const table = declarations('.md table')

    expect(table).toContain('border-collapse: collapse')
    expect(table).toContain('width: max-content')
    // The cell rule keeps every declaration it had: the wrap broke no hairline.
    const cell = declarations('.md th, .md td')
    expect(cell).toContain('border: 1px solid var(--border)')
    expect(cell).toContain('padding: 4px 8px')
    expect(cell).toContain('text-align: left')
  })

  // A fenced block is the one place the wrap stops: it states its own line
  // breaks and already scrolls itself, so code is never cut where it was written.
  it('leaves a fenced block whole, in the block that already scrolls', () => {
    const pre = declarations('.md pre')

    expect(pre).toContain('overflow: auto')
    expect(pre).toContain('overflow-wrap: normal')
  })
})

describe('what the reply draws is unchanged', () => {
  // The fix is CSS only: the renderer still emits the table, its header and the
  // code the model wrote, character for character.
  it('still renders a table with a header, cells and the code the model wrote', () => {
    const json = '{"options":["a"],"values":{"serverVersion":"4.23.0","appPath":"C:\\\\dev\\\\app"}}'
    const html = createMarkdownCache().htmlFor(
      'm1',
      `| what | payload |\n| - | - |\n| config | \`${json}\` |`,
    )

    expect(html).toContain('<table>')
    expect(html).toContain('<th>')
    expect(html).toContain('<td>')
    expect(html).toContain(`<code>${json}</code>`)
  })

  // The columns the reply is read in keep the cap they already had: the wrap is
  // what makes a message fit in them, not a wider box.
  it('keeps the thread scroller and its capped column as they were', () => {
    expect(declarations('.thread')).toContain('overflow: auto')
    expect(declarations('.thread-in')).toContain('max-width: var(--chat-max)')
  })
})

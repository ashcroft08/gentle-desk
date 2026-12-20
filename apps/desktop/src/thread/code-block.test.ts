// Code blocks in a reply (chat-code-blocks T1/T2): a fenced block draws the
// editor's syntax tokens, a language chip and a per-block Copy that copies the
// raw code, while a partial fence stays safe and highlighted as it streams.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import { APP_CSS } from '../styles/sheet'
import { installClipboard } from '../test-support/clipboard'
import { setLanguage } from '../i18n/language.svelte'
import AssistantMessage from './AssistantMessage.svelte'
import Markdown from './Markdown.svelte'
import { codeMarker, fenceLabel, languageForFence, splitReply } from './code-block'
import { createMarkdownCache } from './markdown'

const cache = createMarkdownCache()

function reply(text: string, id = `m-${text}`): HTMLElement {
  const { container } = render(Markdown, { props: { html: cache.htmlFor(id, text) } })
  return container
}

afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

beforeEach(() => {
  setLanguage('en')
})

describe('a code block in a reply', () => {
  it('draws syntax tokens, a language chip and an accessible copy control', () => {
    const container = reply(
      '```ts\nconst total = 42 // note\nfunction run(): Result { return "ok" }\n```',
    )

    expect(container.querySelector('.cb-lang')?.textContent).toBe('ts')
    expect(container.querySelector('pre code .tok-kw')?.textContent).toBe('const')
    expect(container.querySelector('pre code .tok-num')?.textContent).toBe('42')
    expect(container.querySelector('pre code .tok-com')?.textContent).toBe('// note')
    expect(container.querySelector('pre code .tok-fn')?.textContent).toBe('run')
    expect(container.querySelector('pre code .tok-type')?.textContent).toBe('Result')
    expect(container.querySelector('pre code .tok-str')?.textContent).toBe('"ok"')
    const button = within(container).getByRole('button', { name: 'Copy code' })
    expect(button.getAttribute('aria-label')).toBe('Copy code')
  })

  it('copies only the raw code and says the copied word in place', async () => {
    vi.useFakeTimers()
    const clipboard = installClipboard()
    const raw = 'const x = 1\nconsole.log("hi")'
    const container = reply(`\`\`\`ts\n${raw}\n\`\`\``)
    const button = within(container).getByRole('button', { name: 'Copy code' })

    await fireEvent.click(button)

    expect(clipboard.written).toEqual([raw])
    expect(button.textContent).toContain('Copied')
    expect(within(container).getByRole('status').textContent).toBe('Copied')

    await vi.advanceTimersByTimeAsync(1500)
    expect(button.textContent).not.toContain('Copied')
    expect(button.textContent).toContain('Copy code')
  })

  it('says a copy the system refused and leaves the clipboard untouched', async () => {
    vi.useFakeTimers()
    const clipboard = installClipboard()
    clipboard.refuse()
    const container = reply('```ts\nconst x = 1\n```')
    const button = within(container).getByRole('button', { name: 'Copy code' })

    await fireEvent.click(button)

    expect(clipboard.written).toEqual([])
    expect(button.textContent).toContain("Couldn't copy")
    expect(within(container).getByRole('status').textContent).toBe("Couldn't copy")
  })

  it('speaks Spanish for the copy label and its feedback', async () => {
    setLanguage('es')
    installClipboard()
    const container = reply('```ts\nconst x = 1\n```')
    const button = within(container).getByRole('button', { name: 'Copiar código' })

    await fireEvent.click(button)

    expect(button.textContent).toContain('Copiado')
  })

  it('keeps hostile code escaped and drops injected markup', () => {
    const container = reply('```js\nconst evil = "</div><img src=x onerror=alert(1)>"\n```')

    expect(container.querySelector('img')).toBeNull()
    expect(container.querySelector('[onerror]')).toBeNull()
    expect(container.querySelector('script')).toBeNull()
    expect(container.querySelector('pre code')?.textContent).toContain(
      'const evil = "</div><img src=x onerror=alert(1)>"',
    )
    expect(container.querySelector('pre code .tok-kw')?.textContent).toBe('const')
  })

  it('shows an untrusted fence language as text, never as markup', () => {
    const hostile = '"><img/src=x/onerror=alert(1)>'
    const container = reply(`\`\`\`${hostile}\nconst x = 1\n\`\`\``)

    expect(container.querySelector('img')).toBeNull()
    expect(container.querySelector('[onerror]')).toBeNull()
    expect(container.querySelector('.cb-lang')?.textContent).toBe(hostile)
  })

  it('draws a fence while it is still streaming and highlights it when it closes', () => {
    const streaming = createMarkdownCache()
    const partial = streaming.htmlFor('m-stream', 'Intro\n\n```ts\nconst total =')
    const open = render(Markdown, { props: { html: partial } }).container

    expect(open.textContent).toContain('Intro')
    expect(open.querySelector('.cb-lang')?.textContent).toBe('ts')
    expect(open.querySelector('pre code .tok-kw')?.textContent).toBe('const')
    cleanup()

    const full = streaming.htmlFor('m-stream', 'Intro\n\n```ts\nconst total = 1\n```')
    const closed = render(Markdown, { props: { html: full } }).container
    expect(closed.querySelector('pre code .tok-num')?.textContent).toBe('1')
    cleanup()

    const opening = render(Markdown, {
      props: { html: streaming.htmlFor('m-open', '```py') },
    }).container
    expect(opening.querySelector('.cb-lang')?.textContent).toBe('py')
  })

  it('gives each block its own chip, highlight and copy', async () => {
    const clipboard = installClipboard()
    const container = reply(
      '```ts\nconst a = 1\n```\n\n```python\ndef run():\n    return "hi"\n```',
    )
    const blocks = [...container.querySelectorAll('.cb')]

    expect(blocks).toHaveLength(2)
    expect(blocks.map((block) => block.querySelector('.cb-lang')?.textContent)).toEqual([
      'ts',
      'python',
    ])
    expect(blocks[0].querySelector('pre code .tok-num')?.textContent).toBe('1')
    expect(blocks[1].querySelector('pre code .tok-kw')?.textContent).toBe('def')
    await fireEvent.click(within(container).getAllByRole('button', { name: 'Copy code' })[1])
    expect(clipboard.written).toEqual(['def run():\n    return "hi"'])
  })

  it('labels a bare fence as text and leaves unknown languages plain', () => {
    const bare = reply('```\njust text\n```')

    expect(bare.querySelector('.cb-lang')?.textContent).toBe('text')
    expect(bare.querySelector('pre code')?.textContent).toContain('just text')
    expect(bare.querySelector('.tok-kw')).toBeNull()
    cleanup()

    const unknown = reply('```mystery\n<x>\n```')
    expect(unknown.querySelector('.cb-lang')?.textContent).toBe('mystery')
    expect(unknown.querySelector('pre code .tok-kw')).toBeNull()
    expect(unknown.querySelector('pre code')?.textContent).toContain('<x>')
  })

  it('works in an assistant message and keeps the reply Copy unchanged', async () => {
    const clipboard = installClipboard()
    const text = 'Here:\n\n```ts\nconst x = 1\n```'
    const html = cache.htmlFor('m-assistant', text)
    const { container } = render(AssistantMessage, { props: { text, html, copyable: true } })

    await fireEvent.click(within(container).getByRole('button', { name: 'Copy code' }))
    await fireEvent.click(within(container).getByRole('button', { name: 'Copy' }))

    expect(clipboard.written).toEqual(['const x = 1', text])
  })
})

describe('the code fence helpers', () => {
  it('maps fence info strings to editor languages and display labels', () => {
    expect(languageForFence('ts')).toBe('ts')
    expect(languageForFence('typescript title=x')).toBe('ts')
    expect(languageForFence('python')).toBe('python')
    expect(languageForFence('bash')).toBe('shell')
    expect(languageForFence('')).toBe('plain')
    expect(languageForFence('mystery')).toBe('plain')
    expect(fenceLabel('ts title="x"')).toBe('ts')
    expect(fenceLabel('   ')).toBe('text')
  })

  it('round-trips a marker with unicode and leaves malformed markers as html', () => {
    const marker = codeMarker('const x = "é"\n', 'ts')
    expect(splitReply(`<p>hi</p>${marker}<p>bye</p>`)).toEqual([
      { kind: 'html', html: '<p>hi</p>', key: 'h0' },
      { kind: 'code', code: 'const x = "é"\n', lang: 'ts', key: 'c1' },
      { kind: 'html', html: '<p>bye</p>', key: 'h2' },
    ])
    expect(splitReply('<!--gentle-code:***-->')).toEqual([
      { kind: 'html', html: '<!--gentle-code:***-->', key: 'h0' },
    ])
  })

  it('keeps d2 markers and code markers apart in one reply', () => {
    const code = codeMarker('a = 1', 'py')
    const d2 = `<!--gentle-d2:${btoa('a -> b')}-->`

    expect(splitReply(`${code}${d2}`)).toEqual([
      { kind: 'code', code: 'a = 1', lang: 'py', key: 'c0' },
      { kind: 'd2', source: 'a -> b', key: 'd1' },
    ])
  })
})

describe('the code block styles', () => {
  it('colors the tokens with the shared syntax variables and tones the copy feedback', () => {
    expect(APP_CSS).toMatch(/\.cb \.tok-kw[^{]*\{[^}]*var\(--syn-kw\)/s)
    expect(APP_CSS).toMatch(/\.cb-copy\.cb-copied\s*\{[^}]*var\(--success\)/s)
    expect(APP_CSS).toMatch(/\.cb-copy\.cb-failed\s*\{[^}]*var\(--danger\)/s)
  })
})

import { describe, expect, it } from 'vitest'
import { highlightToHtml, languageForPath, MAX_HIGHLIGHT } from './syntax'

describe('the editor highlighter', () => {
  it('maps file names and extensions to a language, else plain', () => {
    expect(languageForPath('src/app.ts')).toBe('ts')
    expect(languageForPath('src/view.svelte')).toBe('html')
    expect(languageForPath('package.json')).toBe('json')
    expect(languageForPath('styles/app.css')).toBe('css')
    expect(languageForPath('docs/README.md')).toBe('markdown')
    expect(languageForPath('src/main.rs')).toBe('rust')
    expect(languageForPath('tools/run.sh')).toBe('shell')
    expect(languageForPath('.gitignore')).toBe('config')
    expect(languageForPath('Dockerfile')).toBe('shell')
    expect(languageForPath('notes.unknown')).toBe('plain')
  })

  it('colors keywords, strings, numbers, comments, functions and types in JS/TS', () => {
    const html = highlightToHtml('const total = 42 // note\nfunction run(): Result { return "ok" }\n', 'ts')
    expect(html).toContain('<span class="tok-kw">const</span>')
    expect(html).toContain('<span class="tok-num">42</span>')
    expect(html).toContain('<span class="tok-com">// note</span>')
    expect(html).toContain('<span class="tok-fn">run</span>')
    expect(html).toContain('<span class="tok-type">Result</span>')
    expect(html).toContain('<span class="tok-str">"ok"</span>')
    expect(html).toContain('<span class="tok-kw">return</span>')
  })

  it('colors JSON keys, strings, numbers and literals', () => {
    const html = highlightToHtml('{"name": "gentle", "count": 3, "ok": true}', 'json')
    expect(html).toContain('<span class="tok-prop">"name"</span>')
    expect(html).toContain('<span class="tok-str">"gentle"</span>')
    expect(html).toContain('<span class="tok-num">3</span>')
    expect(html).toContain('<span class="tok-num">true</span>')
  })

  it('colors markdown headings, links, code, quotes and emphasis', () => {
    const html = highlightToHtml(
      '# Title\n\n> quote\n\n- item with *emphasis*\n\n[link](https://x.dev)\n\n`code`\n',
      'markdown',
    )
    expect(html).toContain('<span class="tok-head"># Title</span>')
    expect(html).toContain('<span class="tok-com">&gt; quote</span>')
    expect(html).toContain('<span class="tok-link">[link](https://x.dev)</span>')
    expect(html).toContain('<span class="tok-str">`code`</span>')
    expect(html).toContain('<span class="tok-em">*emphasis*</span>')
  })

  it('separates constants, literals, properties, decorators and builtins in TS', () => {
    const html = highlightToHtml(
      '@route\nconst MAX_FILES = 10n\ntrue; console.log(obj.value, run())\n',
      'ts',
    )
    expect(html).toContain('<span class="tok-fn">@route</span>')
    expect(html).toContain('<span class="tok-num">MAX_FILES</span>')
    expect(html).toContain('<span class="tok-num">10n</span>')
    expect(html).toContain('<span class="tok-num">true</span>')
    expect(html).toContain('<span class="tok-var">console</span>')
    expect(html).toContain('<span class="tok-fn">log</span>')
    expect(html).toContain('<span class="tok-prop">value</span>')
    expect(html).toContain('<span class="tok-fn">run</span>')
  })

  it('colors CSS element selectors and Python builtins and SQL keywords in any case', () => {
    const css = highlightToHtml('body { margin: 8px; }', 'css')
    expect(css).toContain('<span class="tok-tag">body</span>')

    const python = highlightToHtml('def run(self):\n    print("hi")\n', 'python')
    expect(python).toContain('<span class="tok-kw">def</span>')
    expect(python).toContain('<span class="tok-fn">run</span>')
    expect(python).toContain('<span class="tok-kw">self</span>')
    expect(python).toContain('<span class="tok-type">print</span>')
    expect(python).toContain('<span class="tok-str">"hi"</span>')

    const sql = highlightToHtml('select id from users where id = 1', 'sql')
    expect(sql).toContain('<span class="tok-kw">select</span>')
    expect(sql).toContain('<span class="tok-kw">from</span>')
    expect(sql).toContain('<span class="tok-num">1</span>')

    const html = highlightToHtml('<!DOCTYPE html><p class="a">x</p>', 'html')
    expect(html).toContain('<span class="tok-kw">&lt;!DOCTYPE html&gt;</span>')
  })

  it('colors HTML tags, attributes and strings, and CSS selectors and values', () => {
    const html = highlightToHtml('<a href="https://x.dev">x</a>', 'html')
    expect(html).toContain('<span class="tok-tag">&lt;a</span>')
    expect(html).toContain('<span class="tok-attr">href</span>')
    expect(html).toContain('<span class="tok-str">"https://x.dev"</span>')

    const css = highlightToHtml('.btn { color: #ff76c4; padding: 8px; }', 'css')
    expect(css).toContain('<span class="tok-tag">.btn</span>')
    expect(css).toContain('<span class="tok-prop">color</span>')
    expect(css).toContain('<span class="tok-num">#ff76c4</span>')
  })

  it('escapes raw HTML and never emits it as markup', () => {
    const html = highlightToHtml('<script>alert(1)</script> & more', 'plain')
    expect(html).toBe('&lt;script&gt;alert(1)&lt;/script&gt; &amp; more')
    const js = highlightToHtml('const x = "</div><img src=x onerror=alert(1)>"', 'js')
    expect(js).not.toContain('<img')
    expect(js).not.toContain('</div>')
    expect(js).toContain('&lt;/div&gt;')
  })

  it('leaves plain text uncolored and huge buffers as escaped text', () => {
    expect(highlightToHtml('const x = 1', 'plain')).toBe('const x = 1')
    expect(highlightToHtml('a < b', 'plain')).toBe('a &lt; b')
    const huge = 'x'.repeat(MAX_HIGHLIGHT + 1) + '<'
    const out = highlightToHtml(huge, 'js')
    expect(out).not.toContain('<span')
    expect(out.endsWith('&lt;')).toBe(true)
  })
})

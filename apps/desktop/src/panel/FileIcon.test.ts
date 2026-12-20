// The built-in file-type icons of the Cambios explorer: common extensions and
// names get a compact colored badge; unknown files keep the generic file icon.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render } from '@testing-library/svelte'
import FileIcon from './FileIcon.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

afterEach(cleanup)

describe('the file-type icon', () => {
  it('draws a colored badge for common extensions and exact file names', () => {
    for (const [name, label] of [
      ['src/app.ts', 'TS'],
      ['src/index.js', 'JS'],
      ['docs/informe.pdf', 'PDF'],
      ['README.md', 'MD'],
      ['package.json', 'NPM'],
      ['Cargo.toml', 'RS'],
      ['.gitignore', 'GIT'],
    ] as const) {
      const { container } = render(FileIcon, { props: { name } })
      const icon = container.querySelector('.fi-icon')
      expect(icon, `${name} has a badge`).not.toBeNull()
      expect(icon?.querySelector('text')?.textContent).toBe(label)
      expect(icon?.querySelector('rect')?.getAttribute('fill')).toBeTruthy()
    }
  })

  it('draws a picture glyph for images', () => {
    const { container } = render(FileIcon, { props: { name: 'docs/logo.png' } })
    expect(container.querySelector('.fi-icon text')).toBeNull()
    expect(container.querySelectorAll('.fi-icon path').length).toBe(1)
  })

  it('falls back to the plain file glyph for an unknown type', () => {
    const { container } = render(FileIcon, { props: { name: 'notes.unknown' } })
    expect(container.querySelector('.fi-icon')).toBeNull()
    expect(container.querySelector('svg')).not.toBeNull()
  })
})

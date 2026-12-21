// The composer's in-box images and inline marker chips (composer-queued-redesign
// S1/T2): the attached images live inside the composer box as numbered tiles
// matching their `[img#N]` marker, and the text draws every marker as an inline
// chip while the textarea keeps the plain text, caret and input.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import type { ImageView } from '../contract/bindings'
import { APP_CSS } from '../styles/sheet'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import Composer from './Composer.svelte'

/** The body of the rule whose selector is `selector`, in the app sheet. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = APP_CSS.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

function image(id: string, name: string): ImageView {
  return { id, name, preview_url: `http://gentle-image.localhost/${id}` }
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})

afterEach(cleanup)

describe('the images inside the composer', () => {
  it('draws the numbered tiles inside the composer box, matching the markers', () => {
    const { container } = render(Composer, {
      props: { chat: 'c1', images: [image('img-1', 'a.png'), image('img-2', 'b.png')] },
    })

    const form = container.querySelector('form.composer') as HTMLElement
    const shots = form.querySelectorAll('.shots .shot')
    expect(shots).toHaveLength(2)
    expect(shots[0].textContent).toContain('#1')
    expect(shots[1].textContent).toContain('#2')
    // The images belong inside the border now, never in a row above it.
    expect(container.querySelector('.composer-dock > .shots')).toBeNull()
  })

  it('draws each [img#N] marker as an inline chip while the textarea keeps the plain text', async () => {
    const { container } = render(Composer, { props: { chat: 'c1' } })
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement

    await fireEvent.input(box, { target: { value: 'hola [img#1] y [img#2] mundo' } })

    const tokens = Array.from(container.querySelectorAll('.msg-mirror .tok')).map(
      (token) => token.textContent?.trim() ?? '',
    )
    expect(tokens).toEqual(['#1', '#2'])
    expect(container.querySelectorAll('.msg-mirror .tok svg')).toHaveLength(2)
    // The textarea still carries the literal markers the send expects.
    expect(box.value).toBe('hola [img#1] y [img#2] mundo')
  })
})

describe('the pasted-image marker keeps the textarea layout metrics', () => {
  it('measures each chip by a hidden literal [img#N] sizer outside the chip', async () => {
    const { container } = render(Composer, { props: { chat: 'c1' } })
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement

    await fireEvent.input(box, { target: { value: 'hola [img#1] y [img#12] mundo' } })

    const markers = Array.from(container.querySelectorAll('.msg-mirror .tok-wrap'))
    expect(markers).toHaveLength(2)
    expect(markers.map((wrap) => wrap.querySelector('.tok-sizer')?.textContent)).toEqual([
      '[img#1]',
      '[img#12]',
    ])
    for (const wrap of markers) {
      const sizer = wrap.querySelector('.tok-sizer')
      const tok = wrap.querySelector('.tok')
      expect(sizer).not.toBeNull()
      expect(tok).not.toBeNull()
      // The literal text sets the footprint; the visual chip must not contain it.
      expect(sizer?.contains(tok)).toBe(false)
      expect(tok?.querySelector('.tok-sizer')).toBeNull()
      expect(tok?.textContent?.trim()).toMatch(/^#\d+$/)
      expect(tok?.querySelector('svg')).not.toBeNull()
    }
  })

  it('sizes the marker from the hidden literal sizer and takes the visual chip out of flow', () => {
    const wrap = rule('.msg-mirror .tok-wrap')
    expect(wrap).toContain('position: relative')
    expect(wrap).toContain('display: inline-block')
    expect(wrap).toContain('vertical-align: baseline')

    const sizer = rule('.msg-mirror .tok-sizer')
    expect(sizer).toContain('visibility: hidden')

    const tok = rule('.msg-mirror .tok')
    expect(tok).toContain('position: absolute')
    expect(tok).toContain('inset: 0')
    expect(tok).not.toMatch(/\bmargin\s*:/)
  })
})

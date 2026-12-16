// The phone's header and its connection mark (phone-access S5): the title, the
// context line under it, the arrow that goes up one level, and the ONE rule the
// artboard gives the connection - a green dot while the stream is open, and a thin
// band instead when it is not.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { phoneCopy } from '../copy'
import Band from './Band.svelte'
import Header from './Header.svelte'

const ES = phoneCopy('es')

afterEach(cleanup)

describe('the header of a screen', () => {
  it("draws the title, the context line and the element's own name for the live mark", () => {
    render(Header, {
      title: 'Seguimos con gentle-desk',
      subtitle: 'gentle-desk \u00b7 Claude Sonnet 5.5',
      back: ES.backToChats,
      onBack: () => {},
      live: true,
      copy: ES,
    })

    expect(screen.getByRole('heading', { name: 'Seguimos con gentle-desk' })).toBeTruthy()
    expect(screen.getByText('gentle-desk \u00b7 Claude Sonnet 5.5')).toBeTruthy()
    // The dot is not the only signal: its own word travels for a screen reader.
    expect(screen.getByText('En vivo')).toBeTruthy()
  })

  it('draws no dot while the stream is closed, and no arrow on the inbox', () => {
    render(Header, { title: 'Chats', subtitle: null, back: null, onBack: null, live: false, copy: ES })

    expect(screen.queryByText('En vivo')).toBeNull()
    expect(screen.queryByRole('button')).toBeNull()
    expect(screen.getByRole('heading', { name: 'Chats' })).toBeTruthy()
  })

  it('names the arrow with the level it goes up, and answers a tap', async () => {
    const onBack = vi.fn()
    render(Header, {
      title: 'gentle-ai-verify',
      back: ES.backToAgents,
      onBack,
      live: true,
      copy: ES,
    })

    await fireEvent.click(screen.getByRole('button', { name: 'Volver a los agentes' }))

    expect(onBack).toHaveBeenCalledTimes(1)
  })

  it('speaks English when the app speaks English', () => {
    render(Header, { title: 'Chats', live: true, copy: phoneCopy('en') })

    expect(screen.getByText('Live')).toBeTruthy()
  })

  it('draws the online chip the inbox asks for, and nothing on screens that omit it', () => {
    render(Header, { title: 'Chats', onBack: null, status: ES.online, copy: ES })

    const chip = screen.getByText(ES.online).closest('.pwa-online')
    expect(chip).toBeTruthy()
    expect(chip?.querySelector('.pwa-online-dot')).toBeTruthy()
    cleanup()
    render(Header, { title: 'Chats', onBack: null, copy: ES })
    expect(screen.queryByText(ES.online)).toBeNull()
  })

  it('draws the reconnecting chip, in both languages, with its own marker', () => {
    render(Header, {
      title: 'Chats',
      onBack: null,
      status: ES.reconnectingChip,
      copy: ES,
    })

    const chip = screen.getByText('Reconectando').closest('.pwa-online')
    expect(chip).toBeTruthy()
    expect(chip?.classList.contains('reconnecting')).toBe(true)
    expect(chip?.querySelector('.pwa-online-dot')).toBeTruthy()

    cleanup()
    const EN = phoneCopy('en')
    render(Header, {
      title: 'Chats',
      onBack: null,
      status: EN.reconnectingChip,
      copy: EN,
    })
    expect(screen.getByText('Reconnecting')).toBeTruthy()
  })
})

describe('the reconnect band', () => {
  it('says the last snapshot is still there while the stream is closed', () => {
    render(Band, { live: false, copy: ES })

    const band = screen.getByRole('status')
    expect(band.textContent).toContain('Reconectando…')
    expect(band.textContent).toContain('lo último que llegó se sigue viendo')
  })

  it('is not there at all while the stream is open', () => {
    render(Band, { live: true, copy: ES })

    expect(screen.queryByRole('status')).toBeNull()
  })

  it('names the dead-stream state when the watchdog lost the computer', () => {
    render(Band, { live: false, silent: true, copy: ES })

    const band = screen.getByRole('status')
    expect(band.textContent).toContain('Sin señal de la computadora hace 30 s')
    expect(band.textContent).toContain('· reconectando')
  })

  it('speaks English for the dead-stream band as well', () => {
    render(Band, { live: false, silent: true, copy: phoneCopy('en') })

    const band = screen.getByRole('status')
    expect(band.textContent).toContain('No signal from the computer for 30 s')
    expect(band.textContent).toContain('· reconnecting')
  })
})

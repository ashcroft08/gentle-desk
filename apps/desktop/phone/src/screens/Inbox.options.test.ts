// The inbox row's options (phone-new-chat S5, T3; artboard H): the three dots are
// always visible on every row, and a long press opens the same options sheet
// without ever triggering the row's normal tap-open.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { chat } from '../../../src/test-support/phone'
import { phoneCopy } from '../copy'
import { optionsCopy } from '../options/copy'
import { LONG_PRESS_MS } from '../options/rules'
import Inbox from './Inbox.svelte'

const ES = phoneCopy('es')
const OPTS = optionsCopy('es')
const CHATS = [
  chat('one', { title: 'Curriculum: armar la carta', mark: 'Idle' }),
  chat('two', { title: 'Seguimos con gentle-desk', mark: 'Working' }),
]

afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

async function settle(): Promise<void> {
  await tick()
  await tick()
}

describe('the chat row three dots', () => {
  it('is always visible on every row, and opens that chat options without opening it', async () => {
    const onOpen = vi.fn()
    const onOptions = vi.fn()
    render(Inbox, {
      chats: CHATS,
      total: 2,
      language: 'es',
      copy: ES,
      onOpen,
      onOptions,
    })

    const dots = screen.getAllByRole('button', { name: OPTS.trigger })
    expect(dots).toHaveLength(CHATS.length)

    const row = screen.getByText('Seguimos con gentle-desk').closest('.pwa-chat') as HTMLElement
    await fireEvent.click(within(row).getByRole('button', { name: OPTS.trigger }))
    await settle()

    expect(onOptions).toHaveBeenCalledTimes(1)
    expect(onOptions.mock.calls[0][0]).toMatchObject({ id: 'two' })
    expect(onOpen).not.toHaveBeenCalled()
  })
})

describe('long press versus tap', () => {
  it('opens the options after a long press and suppresses the click that follows', async () => {
    vi.useFakeTimers()
    const onOpen = vi.fn()
    const onOptions = vi.fn()
    render(Inbox, {
      chats: CHATS,
      total: 2,
      language: 'es',
      copy: ES,
      onOpen,
      onOptions,
    })

    const row = screen.getByText('Curriculum: armar la carta').closest('button') as HTMLElement
    await fireEvent.pointerDown(row, { button: 0 })
    vi.advanceTimersByTime(LONG_PRESS_MS)
    await tick()

    expect(onOptions).toHaveBeenCalledTimes(1)
    expect(onOptions.mock.calls[0][0]).toMatchObject({ id: 'one' })
    expect(onOpen).not.toHaveBeenCalled()

    await fireEvent.pointerUp(row)
    await fireEvent.click(row)
    await settle()

    expect(onOpen).not.toHaveBeenCalled()
    // The suppression is spent: the next ordinary tap opens the chat.
    await fireEvent.click(row)
    await settle()
    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ id: 'one' }))
  })

  it('lets an ordinary short tap open the chat and never the options', async () => {
    vi.useFakeTimers()
    const onOpen = vi.fn()
    const onOptions = vi.fn()
    render(Inbox, {
      chats: CHATS,
      total: 2,
      language: 'es',
      copy: ES,
      onOpen,
      onOptions,
    })

    const row = screen.getByText('Curriculum: armar la carta').closest('button') as HTMLElement
    await fireEvent.pointerDown(row, { button: 0 })
    vi.advanceTimersByTime(LONG_PRESS_MS - 100)
    await fireEvent.pointerUp(row)
    await fireEvent.click(row)
    await settle()

    expect(onOptions).not.toHaveBeenCalled()
    expect(onOpen).toHaveBeenCalledTimes(1)
  })
})

describe('the app-drawn label bubble', () => {
  const BUBBLE_MS = 1500

  it('shows the options label on a long press of the three dots and hides it after the timeout', async () => {
    vi.useFakeTimers()
    const onOpen = vi.fn()
    const onOptions = vi.fn()
    render(Inbox, {
      chats: CHATS,
      total: 2,
      language: 'es',
      copy: ES,
      onOpen,
      onOptions,
    })

    const row = screen.getByText('Seguimos con gentle-desk').closest('.pwa-chat') as HTMLElement
    const dots = within(row).getByRole('button', { name: OPTS.trigger })
    await fireEvent.pointerDown(dots, { button: 0 })
    vi.advanceTimersByTime(LONG_PRESS_MS)
    await tick()

    expect(screen.getByRole('tooltip').textContent).toBe(OPTS.trigger)

    vi.advanceTimersByTime(BUBBLE_MS)
    await tick()
    expect(screen.queryByRole('tooltip')).toBeNull()
    expect(onOptions).not.toHaveBeenCalled()
    expect(onOpen).not.toHaveBeenCalled()
  })

  it('prevents the native context menu on the three dots', async () => {
    render(Inbox, {
      chats: CHATS,
      total: 2,
      language: 'es',
      copy: ES,
      onOpen: vi.fn(),
      onOptions: vi.fn(),
    })

    const row = screen.getByText('Seguimos con gentle-desk').closest('.pwa-chat') as HTMLElement
    const dots = within(row).getByRole('button', { name: OPTS.trigger })
    const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true })
    dots.dispatchEvent(event)

    expect(event.defaultPrevented).toBe(true)
  })

  it('shows the same label on the chat row long press and still opens options', async () => {
    vi.useFakeTimers()
    const onOpen = vi.fn()
    const onOptions = vi.fn()
    render(Inbox, {
      chats: CHATS,
      total: 2,
      language: 'es',
      copy: ES,
      onOpen,
      onOptions,
    })

    const row = screen.getByText('Curriculum: armar la carta').closest('button') as HTMLElement
    await fireEvent.pointerDown(row, { button: 0 })
    vi.advanceTimersByTime(LONG_PRESS_MS)
    await tick()

    expect(onOptions).toHaveBeenCalledTimes(1)
    expect(screen.getByRole('tooltip').textContent).toBe(OPTS.trigger)

    vi.advanceTimersByTime(BUBBLE_MS)
    await tick()
    expect(screen.queryByRole('tooltip')).toBeNull()
  })
})

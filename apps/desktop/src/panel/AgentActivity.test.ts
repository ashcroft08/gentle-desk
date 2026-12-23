// The activity feed jumps to the latest row like the chat thread: the arrow
// shows only while the reader is away from the bottom, clicking it returns to
// the bottom, and a new row while the reader is away does not move the scroll.
import '../test-support/dom-env'
import { afterEach, describe, expect, it } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { HelperThreadView_Serialize as HelperThreadView } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import AgentActivity from './AgentActivity.svelte'

function thread(items = 1): HelperThreadView {
  return {
    id: 'helper-1',
    title: 'T1',
    agent: 'gentle-ai-worker',
    status: 'Running',
    status_label: 'running',
    prompt: 'do the thing',
    prompt_cut: false,
    dropped: 0,
    items: Array.from({ length: items }, (_, index) => ({ kind: 'Note', text: `row ${index}` })),
  } as unknown as HelperThreadView
}

/** jsdom lays nothing out: give the feed a box so scroll numbers are real. */
function box(feed: HTMLElement): void {
  Object.defineProperty(feed, 'scrollHeight', { value: 1000, configurable: true })
  Object.defineProperty(feed, 'clientHeight', { value: 200, configurable: true })
}

afterEach(cleanup)

describe('the agent activity feed follows the bottom like the chat thread', () => {
  it('hides the arrow while the reader is at the bottom', async () => {
    setLanguage('en')
    render(AgentActivity, { props: { thread: thread() } })

    expect(screen.queryByRole('button', { name: /Jump to latest/ })).toBeNull()
  })

  it('shows the arrow after scrolling up and returns to the bottom on click', async () => {
    setLanguage('en')
    const view = render(AgentActivity, { props: { thread: thread() } })
    const feed = view.container.querySelector('.ag-activity-feed') as HTMLElement
    box(feed)
    feed.scrollTop = 100

    await fireEvent.scroll(feed)
    const arrow = await screen.findByRole('button', { name: /Jump to latest/ })
    expect(arrow).toBeTruthy()

    await fireEvent.click(arrow)
    await tick()
    expect(feed.scrollTop).toBe(800)
    expect(screen.queryByRole('button', { name: /Jump to latest/ })).toBeNull()
  })

  it('follows new rows while the reader is at the bottom', async () => {
    setLanguage('en')
    const view = render(AgentActivity, { props: { thread: thread() } })
    const feed = view.container.querySelector('.ag-activity-feed') as HTMLElement
    box(feed)
    feed.scrollTop = 800

    await view.rerender({ thread: thread(4) })
    await tick()

    expect(feed.scrollTop).toBe(800)
    expect(screen.queryByRole('button', { name: /Jump to latest/ })).toBeNull()
  })

  it('returns to the bottom and hides the arrow when another thread opens', async () => {
    setLanguage('en')
    const view = render(AgentActivity, { props: { thread: thread() } })
    const feed = view.container.querySelector('.ag-activity-feed') as HTMLElement
    box(feed)
    feed.scrollTop = 100
    await fireEvent.scroll(feed)
    expect(screen.queryByRole('button', { name: /Jump to latest/ })).toBeTruthy()

    await view.rerender({ thread: { ...thread(), id: 'helper-2' } })
    await tick()

    expect(feed.scrollTop).toBe(800)
    expect(screen.queryByRole('button', { name: /Jump to latest/ })).toBeNull()
  })

  it('does not yank the scroll when rows arrive while the reader is away', async () => {
    setLanguage('en')
    const view = render(AgentActivity, { props: { thread: thread() } })
    const feed = view.container.querySelector('.ag-activity-feed') as HTMLElement
    box(feed)
    feed.scrollTop = 100
    await fireEvent.scroll(feed)

    await view.rerender({ thread: thread(4) })
    await tick()

    expect(feed.scrollTop).toBe(100)
    expect(screen.queryByRole('button', { name: /Jump to latest/ })).toBeTruthy()
  })
})

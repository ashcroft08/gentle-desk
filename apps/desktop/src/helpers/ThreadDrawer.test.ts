// The agent thread's lateral drawer (modals-views T1, S2): a non-modal aside
// beside the chat, with its own title and close control, so the chat stays
// visible and usable. The close control leaves the focus to the shell's callback.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { APP_CSS } from '../styles/sheet'
import { helperThread, saidItem } from '../test-support/helper-thread'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import ThreadDrawer from './ThreadDrawer.svelte'
import { helpersCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The drawer and thread words, in English. */
const copy = helpersCopy('en')

/** The body of the first rule whose selector is exactly `selector`, in `sheet`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setHandler('open_link', () => null)
})

/** Draws one drawer over a thread and returns its callbacks. */
function draw() {
  const onStop = vi.fn()
  const onClose = vi.fn()
  render(ThreadDrawer, {
    props: {
      thread: helperThread({ items: [saidItem('Reading the crate.')] }),
      startedAt: null,
      onStop,
      onClose,
    },
  })
  return { onStop, onClose }
}

describe('the agent thread drawer', () => {
  it('is a non-modal aside with its own title and close control beside the chat', () => {
    draw()

    const drawer = screen.getByRole('complementary', { name: copy.threadLabel })
    expect(drawer.getAttribute('aria-modal')).toBeNull()
    expect(drawer.getAttribute('role')).toBeNull()
    expect(within(drawer).getByRole('heading', { name: copy.threadLabel })).toBeTruthy()
    expect(within(drawer).getByRole('button', { name: copy.closeThread })).toBeTruthy()
    expect(within(drawer).getByRole('region', { name: copy.threadLabel })).toBeTruthy()
    expect(within(drawer).getByText('Reading the crate.')).toBeTruthy()
  })

  it('reports its close control to the shell', async () => {
    const { onClose, onStop } = draw()

    await fireEvent.click(
      within(screen.getByRole('complementary', { name: copy.threadLabel })).getByRole('button', {
        name: copy.closeThread,
      }),
    )

    expect(onClose).toHaveBeenCalledTimes(1)
    expect(onStop).not.toHaveBeenCalled()
  })

  it('keeps its own scroll and a height bounded by the app frame', () => {
    const drawer = ruleIn(APP_CSS, '.thread-drawer')
    expect(drawer).toContain('min-height: 0')
    expect(drawer).toContain('border-left')
    expect(drawer).toContain('display: flex')
    const body = ruleIn(APP_CSS, '.td-body')
    expect(body).toContain('min-height: 0')
    expect(body).toContain('flex: 1')
  })
})

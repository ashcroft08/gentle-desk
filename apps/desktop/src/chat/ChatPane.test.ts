// View B of the welcome screen (welcome-screen T3, S1, S3, R1): a chat with no
// rows yet holds ONE tree - the hero, the thread and the composer dock - and the
// class on the pane is the whole difference. The composer is the same element
// before and after the first row, so the draft, the focus and the chips survive
// the move; the move itself is the FLIP `dock-flip`'s numbers describe.
//
// What a test can prove here: which chat draws the hero (a fresh id with no rows,
// never a stored chat, never one that already has a row), that the composer is the
// same node across the change, and the FLIP's arithmetic against a mocked rect.
// What it CANNOT prove: that the column lands above the middle of a real window or
// that 240 ms ease-out feels like one move - jsdom lays nothing out. The geometry
// is therefore read as TEXT out of the stylesheet, the way Home.layout.test.ts and
// Composer.dock.test.ts read theirs, and the feel is reported as unverified.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import type { ViewState_Serialize } from '../contract/bindings'
import { APP_CSS } from '../styles/sheet'
import { setLanguage } from '../i18n/language.svelte'
import { mediaWindow } from '../test-support/media'
import { jobView, jobsView, panelView } from '../test-support/panel'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { threadOf } from '../thread/view'
import ChatPane from './ChatPane.svelte'
import { chatCopy } from './copy'
import { DOCK_MOVE_MS } from './new-session'
import { chatOf } from './view'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const FOLDER = { name: 'gentle-desk', path: 'C:\\Users\\josep\\dev\\gentle-desk' }
const STORED = 'session:C:\\sessions\\alpha.jsonl'
const MESSAGE = {
  id: 'msg-1',
  role: 'User' as const,
  text: 'hola',
  streaming: false,
  error: null,
  images: [],
}
const ITEMS = [{ kind: 'Message' as const, data: MESSAGE }]

/** The two slices the pane draws, from one pushed state, as App hands them over. */
function slices(over: Partial<ViewState_Serialize> = {}) {
  const state = viewState(over)
  return { chat: chatOf(state), thread: threadOf(state) }
}

/** The dock's distance from the top of the window, as jsdom cannot compute it. */
function rect(top: number): DOMRect {
  return new DOMRect(0, top, 480, 120)
}

/** One animation frame, so the move has taken its first step. */
async function frame(): Promise<void> {
  await new Promise<void>((resolve) => requestAnimationFrame(() => resolve()))
}

/** The body of the first rule whose selector is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = APP_CSS.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

/** The rules inside `@media (query) { ... }`, with their braces balanced. */
function media(query: string): string {
  const at = APP_CSS.indexOf(`@media (${query})`)
  if (at < 0) return ''
  const open = APP_CSS.indexOf('{', at)
  let depth = 0
  for (let index = open; index < APP_CSS.length; index += 1) {
    if (APP_CSS[index] === '{') depth += 1
    if (APP_CSS[index] === '}') {
      depth -= 1
      if (depth === 0) return APP_CSS.slice(open + 1, index)
    }
  }
  return ''
}

/** One rule's body INSIDE a media query, read the way `rule` reads a loose one. */
function scoped(query: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = media(query).match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  setLanguage('en')
})

describe('the hero of a new session', () => {
  it('draws the rose, the title and the folder a fresh chat has no rows in', () => {
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true, foreground_folder: FOLDER }),
    })

    const copy = chatCopy('en')
    expect(screen.getByRole('heading', { level: 2, name: copy.newSessionTitle })).toBeTruthy()
    expect(screen.getByRole('img', { name: copy.roseLabel })).toBeTruthy()
    expect(container.querySelector('.chat-pane')?.className).toBe('chat-pane is-fresh')
  })

  it('keeps the rose after the rekey to its session file while it still has no row', () => {
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: STORED, foreground_fresh: true }),
    })

    expect(
      screen.getByRole('heading', { level: 2, name: chatCopy('en').newSessionTitle }),
    ).toBeTruthy()
    expect(container.querySelector('.chat-pane')?.className).toBe('chat-pane is-fresh')
  })

  it('draws no hero for a stored chat that has no rows yet', () => {
    // A stored chat opens on its file: until those rows land it has none, and it
    // is NOT a new session - the history must never flash a welcome first.
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: STORED }),
    })

    expect(screen.queryByRole('heading', { level: 2 })).toBeNull()
    expect(screen.queryByRole('img')).toBeNull()
    expect(container.querySelector('.chat-pane')?.className).toBe('chat-pane')
    // The thread is drawn instead, and the composer is in its usual place.
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    expect(screen.getByRole('textbox', { name: 'Message' })).toBeTruthy()
  })

  it('never flashes the hero while a stored chat\u2019s rows are on their way', async () => {
    const { container, rerender } = render(ChatPane, {
      props: slices({ foreground_chat: STORED }),
    })
    expect(container.querySelector('.chat-pane')?.className).toBe('chat-pane')

    await rerender(slices({ foreground_chat: STORED, items: ITEMS }))
    expect(screen.queryByRole('heading', { level: 2 })).toBeNull()
    expect(container.querySelector('.chat-pane')?.className).toBe('chat-pane')
  })

  it('draws no hero for a fresh chat that already has a row', () => {
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true, items: ITEMS }),
    })

    expect(screen.queryByRole('heading', { level: 2 })).toBeNull()
    expect(container.querySelector('.chat-pane')?.className).toBe('chat-pane')
  })

  it('draws no folder line when the chat has no folder to name', () => {
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true }),
    })

    expect(screen.getByRole('heading', { level: 2, name: 'New session' })).toBeTruthy()
    expect(container.querySelector('.new-session-where')).toBeNull()
  })

  it('draws the rose at the size its window affords, capped for the hero', async () => {
    // A maximised window: view A would draw 136 px, but the hero shares its pane
    // with the composer, so it stops at 116 (plus the canvas's own 8 px padding).
    mediaWindow(1600, 1000)
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true }),
    })
    const canvas = container.querySelector('canvas') as HTMLCanvasElement

    await waitFor(() => expect(canvas.style.height).toBe('132px'))
  })

  it('names the hero in the language of the moment', async () => {
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true, foreground_folder: FOLDER }),
    })

    setLanguage('es')
    await waitFor(() =>
      expect(screen.getByRole('heading', { level: 2, name: 'Nueva sesión' })).toBeTruthy(),
    )
    // The folder line is the composer row's; the hero does not repeat it.
    expect(screen.queryByText('en gentle-desk')).toBeNull()
    expect(screen.getByRole('img', { name: 'La rosa de gentle shell' })).toBeTruthy()
    expect(container.querySelector('.chat-pane')?.className).toBe('chat-pane is-fresh')
  })
})

describe('the session mode in the dock', () => {
  const mode = { mode: 'super-yolo', refusal: null, attempt: 0 }

  it('keeps the mode control fixed above the composer, outside the scrolling thread', () => {
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: STORED, items: ITEMS, session_mode: mode }),
    })

    const control = container.querySelector('.chat-pane-dock .chat-pane-status .work-line .mode')
    expect(control?.getAttribute('aria-label')).toContain('Super YOLO')
    // The thread scrolls; the control lives in the dock, so scrolling never hides it.
    expect(container.querySelector('.thread .work-line')).toBeNull()
  })

  it('draws the control in a new chat and lets it change that chat\u2019s mode', async () => {
    const view = slices({
      foreground_chat: 'new-1',
      foreground_fresh: true,
      session_mode: { mode: 'normal', refusal: null, attempt: 0 },
    })
    setHandler('dispatch_intent', () => viewState())
    const { container } = render(ChatPane, { props: view })

    const button = container.querySelector('.chat-pane.is-fresh .chat-pane-status .work-line .mode') as HTMLButtonElement
    expect(button.getAttribute('aria-label')).toContain('Normal')

    await fireEvent.click(button)
    await fireEvent.click(screen.getByRole('menuitemradio', { name: /Auto/ }))

    const writes = handlerArgs('dispatch_intent')
      .map((args) => args.intent as { type: string; data?: { chat_id?: string; mode?: string } })
      .filter((intent) => intent.type === 'SetSessionMode')
    expect(writes).toEqual([
      { type: 'SetSessionMode', data: { chat_id: 'new-1', mode: 'auto' } },
    ])
  })

  it('lines the status row up with the composer column, fresh chat included', () => {
    expect(rule('.chat-pane-status')).toContain('width: min(var(--chat-max), calc(100% - 48px))')
    expect(rule('.chat-pane.is-fresh .chat-pane-status')).toContain('width: min(var(--fresh-max), 100%)')
  })
})

describe('the review-mode slice in the status row (ui-polish S2)', () => {
  it('passes the chat panel review data down to the shield chip card', async () => {
    render(ChatPane, {
      props: slices({
        foreground_chat: STORED,
        items: ITEMS,
        panel: panelView({
          review: { effective: 'enabled', source: 'global', global: 'enabled', clone: 'disabled' },
        }),
      }),
    })

    const chip = screen.getByRole('button', { name: 'Review mode: On' })
    await fireEvent.click(chip)
    const pop = screen.getByRole('dialog', { name: 'Review mode' })
    expect(pop.textContent).toContain('On for this repository.')
    expect(pop.textContent).toContain('All repositories')
  })

  it('draws no review chip when the panel has no review, helpers or jobs', () => {
    render(ChatPane, {
      props: slices({
        foreground_chat: STORED,
        items: ITEMS,
        panel: panelView({ review: null }),
      }),
    })

    expect(screen.queryByRole('button', { name: /Review mode/ })).toBeNull()
  })
})

describe('the background jobs popover wiring (jobs-popover-only S2)', () => {
  it('passes jobs and jobs_can_cancel down and cancels through cancel_job', async () => {
    setHandler('cancel_job', () => jobView('j1', { status: 'stopped', ended_at: 2_000 }))
    const job = jobView('j1', {
      label: 'cargo test --workspace',
      status: 'running',
      started_at: 1_000,
      ended_at: null,
    })
    const { rerender } = render(ChatPane, {
      props: slices({
        foreground_chat: STORED,
        items: ITEMS,
        panel: panelView({ jobs: jobsView([job]), jobs_can_cancel: true }),
      }),
    })

    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    const pop = screen.getByRole('dialog', { name: 'Background jobs' })
    expect(pop.textContent).toContain('cargo test --workspace')
    await fireEvent.click(within(pop).getByRole('button', { name: 'Stop job' }))
    await waitFor(() => expect(handlerArgs('cancel_job')).toEqual([{ jobId: 'j1', chatId: null }]))

    // A child without cancel_job draws no cancel control.
    await rerender(
      slices({
        foreground_chat: STORED,
        items: ITEMS,
        panel: panelView({ jobs: jobsView([job]), jobs_can_cancel: false }),
      }),
    )
    expect(within(screen.getByRole('dialog', { name: 'Background jobs' })).queryByRole('button', { name: 'Stop job' })).toBeNull()
  })
})

describe('the lazy start of a new chat', () => {
  /** The intents the pane sent, oldest first. */
  function intents(): unknown[] {
    return handlerArgs('dispatch_intent').map((args) => args.intent)
  }

  /** The one ask Rust starts a new chat's child with (welcome-screen T4, R2). */
  function started(chat: string) {
    return { type: 'EnsureStarted', data: { chat_id: chat } }
  }

  it('asks Rust for the child of a new chat, once, as its box comes to the front', async () => {
    const { rerender } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true }),
    })
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement

    expect(intents()).toEqual([started('new-1')])

    // A push that names the same chat, and the user's own typing in the box: the
    // ask is behind the chat, so none of it asks again.
    await rerender(slices({ foreground_chat: 'new-1', foreground_fresh: true }))
    await fireEvent.input(box, { target: { value: 'una idea' } })
    await fireEvent.input(box, { target: { value: 'una idea entera' } })

    expect(intents()).toEqual([started('new-1')])
  })

  it('asks no child start for a stored chat, however much is typed in it', async () => {
    // A stored chat started its child when its row was opened: the trigger is a
    // NEW chat's, and a session path is not one. (The session mode read is a
    // different ask and is not a start.)
    const { rerender } = render(ChatPane, { props: slices({ foreground_chat: STORED }) })
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    const starts = () => intents().filter((intent) => (intent as { type: string }).type === 'EnsureStarted')

    await fireEvent.input(box, { target: { value: 'hola' } })
    await rerender(slices({ foreground_chat: STORED }))

    expect(starts()).toEqual([])
  })

  it('asks for the second new chat too, and never for the first one twice', async () => {
    const { rerender } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true }),
    })

    await rerender(slices({ foreground_chat: 'new-2', foreground_fresh: true }))
    await rerender(slices({ foreground_chat: 'new-2', foreground_fresh: true }))

    expect(intents()).toEqual([started('new-1'), started('new-2')])
  })

  it('asks nothing while no chat is open', () => {
    render(ChatPane, { props: slices() })

    expect(intents()).toEqual([])
  })
})

describe('the composer that moves', () => {
  it('is the same element before and after the first row, with its draft', async () => {
    const first = slices({
      foreground_chat: 'new-1',
      foreground_fresh: true,
      foreground_folder: FOLDER,
    })
    const { container, rerender } = render(ChatPane, { props: first })
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    const form = container.querySelector('.composer')
    await fireEvent.input(box, { target: { value: 'una idea a medio escribir' } })

    await rerender(
      slices({
        foreground_chat: 'new-1',
        foreground_fresh: false,
        foreground_folder: FOLDER,
        items: ITEMS,
      }),
    )

    // The very node, not a second composer: the draft came with it.
    expect(screen.getByRole('textbox', { name: 'Message' })).toBe(box)
    expect(box.value).toBe('una idea a medio escribir')
    expect(container.querySelector('.composer')).toBe(form)
    expect(container.querySelector('.chat-pane')?.className).toBe('chat-pane')
  })
})

describe('the move to the bottom', () => {
  it('pushes the dock back to where it was and lets it travel in 240 ms', async () => {
    // No reduced-motion preference: this window animates.
    mediaWindow(1200, 900)
    const first = slices({ foreground_chat: 'new-1', foreground_fresh: true })
    const { container, rerender } = render(ChatPane, { props: first })
    const pane = container.querySelector('.chat-pane') as HTMLElement
    const dock = container.querySelector('.chat-pane-dock') as HTMLElement
    // jsdom lays nothing out, so the dock's top follows the state the pane is in -
    // which also pins the ORDER: measured while the class is still there, and
    // again once it is gone.
    dock.getBoundingClientRect = () => rect(pane.classList.contains('is-fresh') ? 200 : 440)

    await rerender(slices({ foreground_chat: 'new-1', foreground_fresh: false, items: ITEMS }))

    // The inverse of the distance it just fell: it starts at the old place.
    expect(dock.style.transform).toBe('translateY(-240px)')
    // One frame later it is on its way, carried by the transition.
    await frame()
    expect(dock.style.transform).toBe('')
    expect(dock.style.transition).toBe(`transform ${DOCK_MOVE_MS}ms ease-out`)
    // And nothing is left behind once it arrives.
    dock.dispatchEvent(new Event('transitionend'))
    expect(dock.style.transition).toBe('')
  })

  it('moves nothing when the window asks for no motion', async () => {
    mediaWindow(1200, 900, { reducedMotion: true })
    const { container, rerender } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true }),
    })
    const pane = container.querySelector('.chat-pane') as HTMLElement
    const dock = container.querySelector('.chat-pane-dock') as HTMLElement
    dock.getBoundingClientRect = () => rect(pane.classList.contains('is-fresh') ? 200 : 440)

    await rerender(slices({ foreground_chat: 'new-1', foreground_fresh: false, items: ITEMS }))
    await frame()

    // Instant: the composer is simply where it belongs.
    expect(dock.style.transform).toBe('')
    expect(dock.style.transition).toBe('')
  })

  it('moves nothing on the first paint, when there is no place to come from', async () => {
    mediaWindow(1200, 900)
    const { container } = render(ChatPane, {
      props: slices({ foreground_chat: 'new-1', foreground_fresh: true }),
    })
    const dock = container.querySelector('.chat-pane-dock') as HTMLElement
    dock.getBoundingClientRect = () => rect(200)

    await frame()

    expect(dock.style.transform).toBe('')
    expect(dock.style.transition).toBe('')
  })
})

describe('the pane’s geometry', () => {
  it('centres the column a little above the middle, and scrolls its overflow', () => {
    const centred = rule('.chat-pane.is-fresh')

    expect(centred).toContain('align-items: center')
    // `safe` keeps the centre for the ordinary case and falls back to the start
    // when the content is taller than the pane, so the top is never unreachable.
    expect(centred).toContain('justify-content: safe center')
    expect(centred).toMatch(/padding:[^;]*clamp\(24px, 8vh, 96px\)/)
    expect(centred).toContain('overflow-y: auto')
  })

  it('caps the composer’s column at --fresh-max, 720 px, so its row is not cut', () => {
    expect(rule('.chat-pane.is-fresh .composer-dock')).toContain('width: min(var(--fresh-max), 100%)')
    // The hero over it takes the same column, so the two stay one block.
    expect(rule('.new-session')).toContain('width: min(var(--fresh-max), 100%)')
    expect(APP_CSS).toMatch(/--fresh-max:\s*720px\s*;/)
  })

  it('takes the thread’s place while the chat has no rows, keeping it mounted', () => {
    expect(rule('.chat-pane.is-fresh .chat-pane-body')).toContain('display: none')
  })

  it('starts a short window at the top, with tighter paddings, still scrolling', () => {
    const short = scoped('max-height: 600px', '.chat-pane.is-fresh')

    expect(short).toContain('justify-content: flex-start')
    expect(short).toMatch(/(?:^|[;{\s])padding\s*:/)
    expect(short).toContain('overflow-y: auto')
  })

  it('gives a narrow window 16 px at the sides', () => {
    expect(scoped('max-width: 640px', '.chat-pane.is-fresh')).toContain('padding-inline: 16px')
  })

  it('keeps the composer’s dock inside the pane at any size', () => {
    // The dock is the pane's own child now: it spans the column, and the box
    // inside it decides its own width (720 px here, the thread's 880 px after).
    expect(rule('.chat-pane-dock')).toContain('width: 100%')
  })

  it('leaves the dock’s own width alone once the chat has rows', () => {
    // PRESERVE: the narrower column is view B's. With rows the box keeps the rule it
    // always had, so it still lines up with the thread's rows.
    expect(rule('.composer-dock')).toContain('width: min(var(--chat-max), calc(100% - 48px))')
  })

  it('names the pane’s state with a class no other rule of the app owns (L: the sidebar’s `.new`)', () => {
    // The pane's first class for "a new session" was `new`, which the sidebar's New
    // session BUTTON already owns (`.new`: a 100%-wide box with a surface background,
    // a border and an accent border on hover). The whole pane inherited it and drew
    // as one giant card. A state class of this pane must appear in the stylesheet
    // only as `.chat-pane.<state>`, never alone.
    const alone = APP_CSS.match(/(^|[^\w.-])\.is-fresh\b/g) ?? []
    const scopedToPane = APP_CSS.match(/\.chat-pane\.is-fresh\b/g) ?? []
    expect(alone.length).toBe(0)
    expect(scopedToPane.length).toBeGreaterThan(0)
    expect(rule('.new')).toContain('height: 38px')
  })

  it('gives the pane’s containers class names of their own, so the Settings dialog’s `.pane-body` is untouched', () => {
    // `SettingsDialog` styles its own `.pane-body` (`.settings-pane .pane-body`). The
    // chat pane's body and dock first took that generic name, which put the chat's
    // `flex: 1 1 0` and `min-height: 0` on the Settings body. No rule of this
    // stylesheet may style a bare `.pane-body` or `.pane-dock`.
    expect(APP_CSS).not.toMatch(/(^|\n)\.pane-body\b/)
    expect(APP_CSS).not.toMatch(/(^|\n)\.pane-dock\b/)
    expect(APP_CSS).toMatch(/\.settings-pane \.pane-body \{/)
    expect(rule('.chat-pane-body')).toContain('flex: 1 1 0')
  })
})

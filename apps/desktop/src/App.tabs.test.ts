// The shell's views (T7b-1, profiles-editor T2c), one test per rule - reshaped by
// status-panel S11, when the Chat | Agentes | Perfil tablist went: no chat means
// no view buttons, the header's Perfil icon draws that chat's own profile in the
// chat's place and its second press (or Escape) brings the chat back, an agent
// thread opened from a status panel card takes the chat's place with a Back to
// chat, and the panel's icon still folds the aside beside whichever view is drawn.

import './test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import type { UiIntent } from './contract/bindings'
import { serveSidebar } from './test-support/sidebar'
import { helperRow, helpersPanel } from './test-support/helpers'
import { helperThread, saidItem } from './test-support/helper-thread'
import { resetTauriMock, viewState } from './test-support/tauri-mock'
import { chatProfile } from './test-support/chat-profile'
import { changesView, panelView } from './test-support/panel'
import { chatCopy } from './chat/copy'
import { helpersCopy, threadHeading } from './helpers/copy'
import { panelCopy } from './panel/copy'
import { profileCopy } from './profile/copy'
import App from './App.svelte'

vi.mock('@tauri-apps/api/core', () => import('./test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('./test-support/tauri-mock').then((m) => m.eventModule()))

/** The header's own words (S11). */
const headerWords = chatCopy('en')

/** The agent thread's own words: its Back control says where it goes (S11). */
const threadWords = helpersCopy('en')

/** The status panel's own words. */
const panelWords = panelCopy('en')

/** A state with the foreground chat open and its helpers panel filled. */
function open(over: Parameters<typeof viewState>[0] = {}) {
  return viewState({
    foreground_chat: 'chat-1',
    foreground_title: 'Tauri skeleton: window and bridge',
    helpers: helpersPanel([helperRow('h1', { title: 'Inventory of sidebar modules' })], {
      running: 1,
    }),
    ...over,
  })
}

/** A state whose child answered every panel tab, so the aside has something to draw. */
function withPanel(over: Parameters<typeof viewState>[0] = {}) {
  return open({
    panel: panelView({ changes: changesView({ count: 2, added: 7, deleted: 1 }) }),
    ...over,
  })
}

/** The intents the app sent, oldest first. */
function intentTypes(intents: UiIntent[]): string[] {
  return intents.map((intent) => intent.type)
}

/** The Perfil icon button (S11): a button, never a tab. */
function profileButton(): HTMLElement {
  return screen.getByRole('button', { name: headerWords.profileToggle })
}

/** The status panel's toggle: its name carries how many agents run (S11). */
function panelToggle(): HTMLElement {
  return screen.getByRole('button', { name: new RegExp(`^${panelWords.label}`) })
}

/** The status panel the header's icon draws beside the chat (S1). */
function panelAside(): HTMLElement {
  return screen.getByRole('complementary', { name: panelWords.label })
}

/** The chat's own composer, which only the chat view draws. */
function composer(): HTMLElement {
  return screen.getByRole('textbox', { name: 'Message' })
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
})

describe('the chat, the profile and an agent thread (S11)', () => {
  it('draws no view buttons while no chat is open', async () => {
    serveSidebar({ view: viewState() })

    render(App)

    await waitFor(() => expect(screen.getByText('No chat open')).toBeTruthy())
    expect(screen.queryByRole('tablist')).toBeNull()
    expect(screen.queryByRole('tab')).toBeNull()
    expect(screen.queryByRole('button', { name: headerWords.profileToggle })).toBeNull()
    // The chat-less header keeps its sidebar toggle.
    expect(screen.getByRole('button', { name: 'Toggle sidebar' })).toBeTruthy()
  })

  it('holds icon buttons only in the header of an open chat', async () => {
    serveSidebar({ view: open() })

    render(App)

    await waitFor(() => expect(profileButton()).toBeTruthy())
    expect(screen.queryByRole('tablist')).toBeNull()
    expect(screen.queryByRole('tab')).toBeNull()
    // The chat is the view: its thread and its composer.
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    expect(composer()).toBeTruthy()
    expect(profileButton().getAttribute('aria-pressed')).toBe('false')
  })

  it('draws the chat profile in the chat place when the Perfil icon is pressed', async () => {
    const fixture = serveSidebar({ view: open({ foreground_chat: 'foreground_chat' }) })
    render(App)
    const button = await waitFor(() => profileButton())

    await fireEvent.click(button)

    expect(button.getAttribute('aria-pressed')).toBe('true')
    await waitFor(() =>
      expect(intentTypes(fixture.intents()).filter((type) => type === 'RefreshChatProfile')).toHaveLength(1),
    )
    expect(fixture.intents().find((intent) => intent.type === 'RefreshChatProfile')).toEqual({
      type: 'RefreshChatProfile',
      data: { chat_id: 'foreground_chat' },
    })

    // Rust answers with that chat's view, drawn where the chat is.
    fixture.view = open({
      foreground_chat: 'foreground_chat',
      chat_profile: chatProfile({ chat_id: 'foreground_chat' }),
    })
    fixture.push()

    const heading = await waitFor(() => screen.getByRole('heading', { level: 2, name: /team/ }))
    // L25: the approximation is the name's TOOLTIP, not a printed line - the name
    // carries it as its accessible description, and no paragraph repeats it.
    const control = heading.querySelector('[aria-describedby]')
    if (control === null) throw new Error('the profile name carries no description')
    expect(
      document.getElementById(control.getAttribute('aria-describedby') ?? '')?.textContent,
    ).toBe(profileCopy('en').approximation)
    // The Profile view has no COMPOSER: it is a view of the chat, not it.
    expect(screen.queryByRole('textbox', { name: 'Message' })).toBeNull()
  })

  it('returns to the chat on the Perfil icon again, and on Escape', async () => {
    serveSidebar({ view: open() })
    render(App)
    const button = await waitFor(() => profileButton())

    await fireEvent.click(button)
    expect(button.getAttribute('aria-pressed')).toBe('true')
    expect(screen.queryByRole('textbox', { name: 'Message' })).toBeNull()

    await fireEvent.click(button)

    expect(button.getAttribute('aria-pressed')).toBe('false')
    expect(composer()).toBeTruthy()

    // Escape is the same way back, wherever the focus is in the view.
    await fireEvent.click(button)
    expect(button.getAttribute('aria-pressed')).toBe('true')

    await fireEvent.keyDown(document.body, { key: 'Escape' })

    expect(button.getAttribute('aria-pressed')).toBe('false')
    expect(composer()).toBeTruthy()
  })

  it('keeps the composer draft and the thread place across a trip to the profile', async () => {
    serveSidebar({
      view: open({
        messages: [
          { id: 'm1', role: 'Assistant', text: 'a long answer', streaming: false, error: null, images: [] },
        ],
      }),
    })
    render(App)
    const box = await screen.findByRole('textbox', { name: 'Message' })
    await fireEvent.input(box, { target: { value: 'half a prompt' } })
    // jsdom lays nothing out, so the reader's place is faked the way a tall
    // thread reports it: more content than the box shows, scrolled up.
    const region = screen.getByRole('region', { name: 'Chat thread' })
    Object.defineProperty(region, 'scrollHeight', { value: 2000, configurable: true })
    Object.defineProperty(region, 'clientHeight', { value: 400, configurable: true })
    region.scrollTop = 120
    await fireEvent.scroll(region)

    await fireEvent.click(profileButton())
    expect(screen.queryByRole('textbox', { name: 'Message' })).toBeNull()
    await fireEvent.click(profileButton())

    // The chat was never unmounted, so both its draft and its place are here.
    expect((composer() as HTMLTextAreaElement).value).toBe('half a prompt')
    expect(screen.getByRole('region', { name: 'Chat thread' }).scrollTop).toBe(120)
  })
})

describe('the status panel beside the chat (status-panel S1-S3, S11)', () => {
  it('shows the thread in the chat place even when the profile was the view (S11)', async () => {
    const fixture = serveSidebar({
      view: withPanel({ helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }) }),
    })
    render(App)
    await waitFor(() => profileButton())
    await fireEvent.click(profileButton())
    await fireEvent.click(panelToggle())

    await fireEvent.click(within(panelAside()).getByRole('button', { name: /explore/ }))

    fixture.view = withPanel({
      selected_helper: 'h1',
      helper_thread: helperThread({ id: 'h1' }),
    })
    fixture.push()

    // The card's thread is what the chat's place shows, never the profile under it.
    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))
    expect(profileButton().getAttribute('aria-pressed')).toBe('false')
  })

  it('stays folded until the header icon asks for it, and folds again (S3)', async () => {
    serveSidebar({ view: withPanel() })
    render(App)
    const toggle = await waitFor(() => panelToggle())
    expect(toggle.getAttribute('aria-pressed')).toBe('false')
    expect(screen.queryByRole('complementary', { name: panelWords.label })).toBeNull()

    await fireEvent.click(toggle)

    expect(toggle.getAttribute('aria-pressed')).toBe('true')
    const aside = panelAside()
    expect(aside.getAttribute('aria-label')).toBe(panelWords.label)
    const list = within(aside).getByRole('tablist', { name: panelWords.tabsLabel })
    expect(within(list).getAllByRole('tab')).toHaveLength(5)
    expect(within(list).getByRole('tab', { name: /^Changes 2/ })).toBeTruthy()

    await fireEvent.click(toggle)

    expect(toggle.getAttribute('aria-pressed')).toBe('false')
    expect(screen.queryByRole('complementary', { name: panelWords.label })).toBeNull()
  })

  it('moves the running agents count onto the panel icon, drawn with the panel closed (S11)', async () => {
    const fixture = serveSidebar({ view: open() })
    render(App)

    const toggle = await waitFor(() =>
      screen.getByRole('button', { name: headerWords.panelToggle + ', 1 agent working' }),
    )
    expect(toggle.querySelector('.sp-count')?.textContent).toBe('1')
    expect(screen.queryByRole('complementary', { name: panelWords.label })).toBeNull()

    // Open or folded, the badge is there: it reports the chat, not the aside.
    await fireEvent.click(toggle)
    expect(toggle.querySelector('.sp-count')?.textContent).toBe('1')

    // Nothing runs any more: the badge goes and the name loses the count.
    fixture.view = open({ helpers: helpersPanel([helperRow('h1')], { running: 0 }) })
    fixture.push()

    await waitFor(() => expect(panelToggle().querySelector('.sp-count')).toBeNull())
  })

  it('opens that agent thread where the chat is when a card there is clicked (S2, S11)', async () => {
    const fixture = serveSidebar({
      view: withPanel({ helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }) }),
    })
    render(App)
    await waitFor(() => profileButton())
    await fireEvent.click(panelToggle())

    await fireEvent.click(within(panelAside()).getByRole('button', { name: /explore/ }))

    // The panel card's own selection path, and nothing new is invented.
    expect(fixture.intents()).toContainEqual({
      type: 'SelectHelper',
      data: { helper_id: 'h1' },
    })

    fixture.view = withPanel({
      helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
      selected_helper: 'h1',
      helper_thread: helperThread({ id: 'h1', items: [saidItem('Reading the crate.')] }),
    })
    fixture.push()

    // The thread takes the chat's place; the panel stays beside it.
    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))
    expect(screen.getByText('Reading the crate.')).toBeTruthy()
    expect(screen.queryByRole('textbox', { name: 'Message' })).toBeNull()
    expect(screen.queryByRole('region', { name: 'Chat thread' })).toBeNull()
    expect(panelAside()).toBeTruthy()
  })

  it('goes back to the chat from the thread, with its own Back control (S11)', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1' }),
      }),
    })
    render(App)
    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))

    await fireEvent.click(screen.getByRole('button', { name: threadWords.back }))

    // iced's CloseHelper: the selection goes and the chat is what is left.
    expect(fixture.intents()).toContainEqual({ type: 'CloseHelper' })

    fixture.view = withPanel()
    fixture.push()

    await waitFor(() => expect(composer()).toBeTruthy())
    expect(screen.queryByRole('region', { name: threadWords.threadLabel })).toBeNull()
  })

  it('still stops the agent whose thread is open, and no other (helper-stop S2)', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1' }),
      }),
    })
    render(App)
    const stop = await waitFor(() =>
      screen.getByRole('button', {
        name: threadWords.stopNamed(threadHeading('explore', 'Inventory of sidebar modules')),
      }),
    )

    await fireEvent.click(stop)

    expect(fixture.intents()).toContainEqual({
      type: 'StopHelper',
      data: { helper_id: 'h1' },
    })
  })

  it('keeps the panel open across a push that moves no panel slice (S8)', async () => {
    // A push that moves no panel slice leaves the aside as it is: the panel is the
    // chat's own state, and a chat switch draws the new one (S8).
    const fixture = serveSidebar({ view: withPanel() })
    render(App)
    await waitFor(() => profileButton())
    await fireEvent.click(panelToggle())

    fixture.view = withPanel()
    fixture.push()

    await waitFor(() => expect(within(panelAside()).getByRole('tab', { name: /^Changes 2/ })).toBeTruthy())
  })
})

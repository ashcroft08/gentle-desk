// The Chat | Helpers | Profile views of the shell (T7b-1, profiles-editor T2c),
// one test per rule: no chat means no tabs, the header's tabs switch the three
// panels, the composer keeps its draft and the thread keeps its place across a
// trip to Helpers, the helpers panel follows the pushed state, opening the
// Profile tab reads that chat's profile once, and - since status-panel S1-S3 -
// the header's icon draws the status panel beside the chat and a card there opens
// that agent's thread in the Agents view.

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
import { panelCopy } from './panel/copy'
import { profileCopy } from './profile/copy'
import App from './App.svelte'

vi.mock('@tauri-apps/api/core', () => import('./test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('./test-support/tauri-mock').then((m) => m.eventModule()))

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

/** Clicks a tab of the header and waits for the panels to follow. */
async function tab(name: RegExp): Promise<void> {
  await fireEvent.click(screen.getByRole('tab', { name }))
  await waitFor(() => expect(screen.getByRole('tab', { name }).getAttribute('aria-selected')).toBe('true'))
}

/** The intents the app sent, oldest first. */
function intentTypes(intents: UiIntent[]): string[] {
  return intents.map((intent) => intent.type)
}

/** The status panel's own words, as the English run draws them. */
const panelWords = panelCopy('en')

/** The status panel's toggle in the chat header (status-panel S3). */
function panelToggle(): HTMLElement {
  return screen.getByRole('button', { name: panelWords.label })
}

/** The status panel the header's icon draws beside the chat (S1). */
function panelAside(): HTMLElement {
  return screen.getByRole('complementary', { name: panelWords.label })
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
})

describe('the Chat | Agents views', () => {
  it('draws no tabs while no chat is open', async () => {
    serveSidebar({ view: viewState() })

    render(App)

    await waitFor(() => expect(screen.getByText('No chat open')).toBeTruthy())
    expect(screen.queryByRole('tablist')).toBeNull()
    expect(screen.queryByRole('tab')).toBeNull()
  })

  it('switches the Chat and Agents panels from the header tablist', async () => {
    serveSidebar({ view: open() })

    render(App)

    await waitFor(() => expect(screen.getByRole('tablist', { name: 'View' })).toBeTruthy())
    // The Chat view is the one drawn first: its thread and its composer.
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    expect(screen.getByRole('textbox', { name: 'Message' })).toBeTruthy()
    expect(screen.queryByRole('listbox', { name: 'Agents' })).toBeNull()

    await tab(/Agents/)

    expect(screen.getByRole('listbox', { name: 'Agents' })).toBeTruthy()
    expect(screen.getByRole('option')).toBeTruthy()
    // The Helpers view has no composer, as 01b draws it.
    expect(screen.queryByRole('textbox')).toBeNull()
  })

  it('keeps the composer draft across a trip to Agents and back', async () => {
    serveSidebar({ view: open() })
    render(App)
    const box = await screen.findByRole('textbox', { name: 'Message' })
    await fireEvent.input(box, { target: { value: 'half a prompt' } })

    await tab(/Agents/)
    await tab(/^Chat$/)

    expect((screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement).value).toBe(
      'half a prompt',
    )
  })

  it('keeps the thread where the reader left it across a trip to Agents', async () => {
    serveSidebar({
      view: open({
        messages: [
          {
            id: 'm1',
            role: 'Assistant',
            text: 'a long answer',
            streaming: false,
            error: null,
            images: [],
          },
        ],
      }),
    })
    render(App)
    const region = await screen.findByRole('region', { name: 'Chat thread' })
    // jsdom lays nothing out, so the reader's place is faked the way a tall
    // thread reports it: more content than the box shows, scrolled up.
    Object.defineProperty(region, 'scrollHeight', { value: 2000, configurable: true })
    Object.defineProperty(region, 'clientHeight', { value: 400, configurable: true })
    region.scrollTop = 120
    await fireEvent.scroll(region)
    expect(region.scrollTop).toBe(120)

    await tab(/Agents/)
    await tab(/^Chat$/)

    expect(screen.getByRole('region', { name: 'Chat thread' }).scrollTop).toBe(120)
  })

  it('draws the open helper thread in the Agents tabpanel when the state carries it', async () => {
    serveSidebar({
      view: open({
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1', items: [saidItem('Reading the crate.')] }),
      }),
    })
    render(App)
    await screen.findByRole('tablist', { name: 'View' })

    await tab(/Agents/)

    expect(screen.getByRole('region', { name: 'Agent thread' })).toBeTruthy()
    expect(screen.getByText('Reading the crate.')).toBeTruthy()
    // T3 (S3): the list is drawn BESIDE the thread, never replaced by it.
    expect(screen.getByRole('listbox', { name: 'Agents' })).toBeTruthy()
  })

  it('draws the agents the pushed state carries when it changes', async () => {
    const fixture = serveSidebar({ view: open() })
    render(App)
    await screen.findByRole('tablist', { name: 'View' })
    await tab(/Agents/)
    expect(screen.queryByRole('option', { name: /Bridge event types/ })).toBeNull()

    fixture.view = open({
      helpers: helpersPanel(
        [
          helperRow('h1', { title: 'Inventory of sidebar modules' }),
          helperRow('h2', { title: 'Bridge event types', status: 'Waiting', status_label: 'waiting' }),
        ],
        { running: 1 },
      ),
    })
    fixture.push()

    await waitFor(() => expect(screen.getAllByRole('option')).toHaveLength(2))
    expect(screen.getByRole('option', { name: /Bridge event types/ })).toBeTruthy()
  })

  it('walks to the third tab with the arrow keys of the header, Profile included', async () => {
    serveSidebar({ view: open() })
    render(App)
    const chatTab = await screen.findByRole('tab', { name: 'Chat' })

    await fireEvent.keyDown(chatTab, { key: 'ArrowRight' })

    await waitFor(() =>
      expect(screen.getByRole('tab', { name: /Agents/ }).getAttribute('aria-selected')).toBe('true'),
    )

    await fireEvent.keyDown(screen.getByRole('tab', { name: /Agents/ }), { key: 'ArrowRight' })

    await waitFor(() =>
      // The Helpers tab carries the working badge, so its name is a regexp here.
      expect(screen.getByRole('tab', { name: 'Profile' }).getAttribute('aria-selected')).toBe('true'),
    )
    expect(document.activeElement).toBe(screen.getByRole('tab', { name: 'Profile' }))
  })

  it('draws the Profile panel of this chat and reads its profile once', async () => {
    const fixture = serveSidebar({ view: open({ foreground_chat: 'foreground_chat' }) })
    render(App)
    await screen.findByRole('tablist', { name: 'View' })

    await tab(/^Profile$/)

    await waitFor(() =>
      expect(intentTypes(fixture.intents()).filter((type) => type === 'RefreshChatProfile')).toHaveLength(1),
    )
    expect(fixture.intents().find((intent) => intent.type === 'RefreshChatProfile')).toEqual({
      type: 'RefreshChatProfile',
      data: { chat_id: 'foreground_chat' },
    })

    // Rust answers with that chat's view, drawn in the panel the tab points at.
    fixture.view = open({
      foreground_chat: 'foreground_chat',
      chat_profile: chatProfile({ chat_id: 'foreground_chat' }),
    })
    fixture.push()

    const panel = document.getElementById('p-profile')
    if (panel === null) throw new Error('the Profile tab points at no panel')
    const heading = await waitFor(() =>
      within(panel).getByRole('heading', { level: 2, name: /team/ }),
    )
    // L25: the approximation is the name's TOOLTIP, not a printed line - the name
    // carries it as its accessible description, and no paragraph repeats it.
    const control = heading.querySelector('[aria-describedby]')
    if (control === null) throw new Error('the profile name carries no description')
    expect(
      document.getElementById(control.getAttribute('aria-describedby') ?? '')?.textContent,
    ).toBe(profileCopy('en').approximation)
    // The Profile view has no COMPOSER either: it is a view of the chat, not it.
    expect(screen.queryByRole('textbox', { name: 'Message' })).toBeNull()
  })
})

describe('the status panel beside the chat (status-panel S1-S3)', () => {
  /** A state whose child answered every tab, so the panel has something to draw. */
  function withPanel(over: Parameters<typeof viewState>[0] = {}) {
    return open({
      panel: panelView({
        changes: changesView({ count: 2, added: 7, deleted: 1 }),
      }),
      ...over,
    })
  }

  it('stays folded until the header icon asks for it, and folds again (S3)', async () => {
    serveSidebar({ view: withPanel() })
    render(App)
    const toggle = await screen.findByRole('button', { name: panelWords.label })
    expect(toggle).toBe(panelToggle())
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

  it('opens that agent thread where the chat is when a card there is clicked (S2)', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
      }),
    })
    render(App)
    await screen.findByRole('tablist', { name: 'View' })
    await fireEvent.click(panelToggle())

    await fireEvent.click(within(panelAside()).getByRole('button', { name: /explore/ }))

    // The Agents tab's own selection path, and the shell's switch to that view.
    expect(fixture.intents()).toContainEqual({
      type: 'SelectHelper',
      data: { helper_id: 'h1' },
    })
    const view = within(screen.getByRole('tablist', { name: 'View' }))
    await waitFor(() =>
      expect(view.getByRole('tab', { name: /^Agents/ }).getAttribute('aria-selected')).toBe('true'),
    )
    // The thread is drawn where the chat is shown, and the panel is still beside it.
    expect(screen.getByRole('listbox', { name: 'Agents' })).toBeTruthy()
    expect(panelAside()).toBeTruthy()
  })

  it('keeps the panel open across a push that moves no panel slice (S8)', async () => {
    // A push that moves no panel slice leaves the aside as it is: the panel is the
    // chat's own state, and a chat switch draws the new one (S8).
    const fixture = serveSidebar({ view: withPanel() })
    render(App)
    await screen.findByRole('tablist', { name: 'View' })
    await fireEvent.click(panelToggle())

    fixture.view = withPanel()
    fixture.push()

    await waitFor(() =>
      expect(
        within(panelAside()).getByRole('tab', { name: /^Changes 2/ }),
      ).toBeTruthy(),
    )
  })
})

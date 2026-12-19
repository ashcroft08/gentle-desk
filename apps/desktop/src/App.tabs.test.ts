// The shell's surfaces over the chat (modals-views T1, S1-S2): no chat means no
// surface buttons; Uso and Perfil open as modal dialogs with a title, close
// control, Escape and focus return while the chat stays mounted; an agent thread
// opens from a panel card in a lateral, non-modal drawer beside the chat with its
// own header, close control and Escape, and the chat's draft and thread place are
// never lost.
import './test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import type { UiIntent } from './contract/bindings'
import { serveSidebar } from './test-support/sidebar'
import { helperRow, helpersPanel } from './test-support/helpers'
import { helperThread, saidItem } from './test-support/helper-thread'
import { handlerArgs, resetTauriMock, setHandler, viewState } from './test-support/tauri-mock'
import { chatProfile } from './test-support/chat-profile'
import { agentClock, changesView, panelView } from './test-support/panel'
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

/** The Usage icon button (header-usage S1): a button beside Perfil. */
function usageButton(): HTMLElement {
  return screen.getByRole('button', { name: headerWords.usageToggle })
}

/** The status panel's toggle: its name carries how many agents run (S11). */
function panelToggle(): HTMLElement {
  return screen.getByRole('button', { name: new RegExp(`^${panelWords.label}`) })
}

/** The status panel the header's icon draws beside the chat (S1). */
function panelAside(): HTMLElement {
  return screen.getByRole('complementary', { name: panelWords.label })
}

/** The chat's own composer, which stays mounted behind every surface. */
function composer(): HTMLElement {
  return screen.getByRole('textbox', { name: 'Message' })
}

/** The Usage modal over the chat (modals-views T1). */
function usageDialog(): HTMLElement {
  return screen.getByRole('dialog', { name: headerWords.usageToggle })
}

/** The Profile modal over the chat (modals-views T1). */
function profileDialog(): HTMLElement {
  return screen.getByRole('dialog', { name: headerWords.profileToggle })
}

/** The agent thread's lateral drawer beside the chat (modals-views T1). */
function threadDrawer(): HTMLElement {
  return screen.getByRole('complementary', { name: threadWords.threadLabel })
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
    const header = profileButton().closest('header')
    if (header === null) throw new Error('the view buttons are not in the chat header')
    // The header keeps icon buttons: the panel draws its own tabs.
    expect(within(header).queryByRole('tablist')).toBeNull()
    expect(within(header).queryByRole('tab')).toBeNull()
    // The chat is the view: its thread and its composer.
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    expect(composer()).toBeTruthy()
    expect(profileButton().getAttribute('aria-pressed')).toBe('false')
  })

  it('opens the chat profile in a modal over the chat when the Perfil icon is pressed', async () => {
    const fixture = serveSidebar({ view: open({ foreground_chat: 'foreground_chat' }) })
    render(App)
    const button = await waitFor(() => profileButton())

    await fireEvent.click(button)

    expect(button.getAttribute('aria-pressed')).toBe('true')
    const dialog = profileDialog()
    expect(dialog.getAttribute('aria-modal')).toBe('true')
    // The chat stays mounted behind the modal.
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    expect(composer()).toBeTruthy()
    await waitFor(() =>
      expect(intentTypes(fixture.intents()).filter((type) => type === 'RefreshChatProfile')).toHaveLength(1),
    )
    expect(fixture.intents().find((intent) => intent.type === 'RefreshChatProfile')).toEqual({
      type: 'RefreshChatProfile',
      data: { chat_id: 'foreground_chat' },
    })

    // Rust answers with that chat's view, drawn inside the modal.
    fixture.view = open({
      foreground_chat: 'foreground_chat',
      chat_profile: chatProfile({ chat_id: 'foreground_chat' }),
    })
    fixture.push()

    await waitFor(() => within(dialog).getByRole('heading', { level: 2, name: /team/ }))
    // L25: the approximation is the In this chat pill's TOOLTIP, not a printed
    // line - the pill carries it as its accessible description.
    const team = within(dialog).getByRole('region', { name: 'team' })
    const pill = within(team).getByText(profileCopy('en').tagHere)
    const control = pill.closest('[aria-describedby]')
    if (control === null) throw new Error('the profile pill carries no description')
    expect(
      document.getElementById(control.getAttribute('aria-describedby') ?? '')?.textContent,
    ).toBe(profileCopy('en').approximation)
    // The modal has a title and its own close control.
    expect(within(dialog).getByRole('heading', { name: headerWords.profileToggle })).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: headerWords.close })).toBeTruthy()
    // The composer behind the modal was never unmounted.
    expect(composer()).toBeTruthy()
  })

  it('closes the profile modal on the Perfil icon again, on its close control, and on Escape', async () => {
    serveSidebar({ view: open() })
    render(App)
    const button = await waitFor(() => profileButton())

    await fireEvent.click(button)
    expect(button.getAttribute('aria-pressed')).toBe('true')
    expect(profileDialog()).toBeTruthy()
    expect(composer()).toBeTruthy()

    await fireEvent.click(button)
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(button.getAttribute('aria-pressed')).toBe('false')
    await waitFor(() => expect(document.activeElement).toBe(button))
    expect(composer()).toBeTruthy()

    // The modal's own close control returns the focus to the header button.
    await fireEvent.click(button)
    const dialog = profileDialog()
    await fireEvent.click(within(dialog).getByRole('button', { name: headerWords.close }))
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(button.getAttribute('aria-pressed')).toBe('false')
    await waitFor(() => expect(document.activeElement).toBe(button))

    // Escape closes it too, and returns the focus there as well.
    await fireEvent.click(button)
    expect(button.getAttribute('aria-pressed')).toBe('true')
    await fireEvent.keyDown(document.body, { key: 'Escape' })

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(button.getAttribute('aria-pressed')).toBe('false')
    expect(composer()).toBeTruthy()
    await waitFor(() => expect(document.activeElement).toBe(button))
  })

  it('keeps its own nested dialogs and menus on top without closing the profile modal (S2)', async () => {
    serveSidebar({
      view: open({
        foreground_chat: 'foreground_chat',
        chat_profile: chatProfile({ chat_id: 'foreground_chat' }),
      }),
    })
    render(App)
    await waitFor(() => profileButton())
    await fireEvent.click(profileButton())
    const dialog = profileDialog()
    await within(dialog).findByRole('heading', { level: 2, name: /team/ })

    // A nested dialog opens over the modal; Escape closes only that inner one.
    await fireEvent.click(
      within(dialog).getByRole('button', { name: profileCopy('en').create.newProfile }),
    )
    const inner = await screen.findByRole('dialog', { name: profileCopy('en').create.title })
    await fireEvent.keyDown(inner, { key: 'Escape' })
    await waitFor(() =>
      expect(screen.queryByRole('dialog', { name: profileCopy('en').create.title })).toBeNull(),
    )
    expect(profileDialog()).toBeTruthy()

    // The profile actions menu is a popover of its own; Escape closes it, not the modal.
    await fireEvent.click(
      within(dialog).getByRole('button', { name: 'Profile actions for team' }),
    )
    const menu = await screen.findByRole('menu', { name: 'Profile actions for team' })
    await fireEvent.keyDown(menu, { key: 'Escape' })
    await waitFor(() => expect(screen.queryByRole('menu')).toBeNull())
    expect(profileDialog()).toBeTruthy()

    // With no nested layer left, Escape closes the modal itself.
    await fireEvent.keyDown(document.body, { key: 'Escape' })
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  })

  it('keeps the composer draft and the thread place across a trip to the profile', async () => {
    serveSidebar({
      view: open({
        items: [
          {
            kind: 'Message',
            data: { id: 'm1', role: 'Assistant', text: 'a long answer', streaming: false, error: null, images: [] },
          },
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
    expect(profileDialog()).toBeTruthy()
    expect((composer() as HTMLTextAreaElement).value).toBe('half a prompt')
    await fireEvent.click(profileButton())

    // The chat was never unmounted, so both its draft and its place are here.
    expect((composer() as HTMLTextAreaElement).value).toBe('half a prompt')
    expect(screen.getByRole('region', { name: 'Chat thread' }).scrollTop).toBe(120)
  })
})

describe('the header Usage modal (header-usage S1)', () => {
  it('opens the usage modal from the header, keeps the chat mounted, and returns by button or Escape', async () => {
    const fixture = serveSidebar({
      view: open({
        usage: {
          status: { type: 'Installed' },
          providers: [
            {
              provider: 'commandcode',
              status: 'Ok',
              plan: 'individual goat',
              error: null,
              limits: [
                {
                  name: 'command code',
                  limit_reached: false,
                  windows: [{ label: '5h', used_percent: 4.7, resets_in: 'resets in 2h' }],
                },
              ],
            },
          ],
        },
      }),
    })
    setHandler('usage_snapshot', () => fixture.view.usage)
    render(App)

    const button = await waitFor(() => usageButton())
    const box = await screen.findByRole('textbox', { name: 'Message' })
    await fireEvent.input(box, { target: { value: 'half a prompt' } })
    expect(handlerArgs('usage_snapshot')).toHaveLength(0)
    expect(handlerArgs('settings_snapshot')).toHaveLength(0)

    await fireEvent.click(button)

    expect(button.getAttribute('aria-pressed')).toBe('true')
    expect(button.getAttribute('data-tip')).toBe(headerWords.usageBack)
    const dialog = usageDialog()
    expect(dialog.getAttribute('aria-modal')).toBe('true')
    expect(within(dialog).getByRole('heading', { name: 'Usage' })).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: headerWords.close })).toBeTruthy()
    // The chat stays mounted and its draft is untouched behind the modal.
    expect((composer() as HTMLTextAreaElement).value).toBe('half a prompt')
    await waitFor(() => expect(within(dialog).getByText('Command Code')).toBeTruthy())
    expect(handlerArgs('usage_snapshot')).toEqual([{ force: false }])
    expect(handlerArgs('settings_snapshot')).toHaveLength(0)

    await fireEvent.click(button)

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(button.getAttribute('aria-pressed')).toBe('false')
    await waitFor(() => expect(document.activeElement).toBe(button))
    expect((composer() as HTMLTextAreaElement).value).toBe('half a prompt')

    await fireEvent.click(button)
    expect(button.getAttribute('aria-pressed')).toBe('true')
    await fireEvent.keyDown(document.body, { key: 'Escape' })

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(button.getAttribute('aria-pressed')).toBe('false')
    expect(composer()).toBeTruthy()
    await waitFor(() => expect(document.activeElement).toBe(button))
  })

  it('closes the usage modal from its close control and returns the focus to the header', async () => {
    const fixture = serveSidebar({
      view: open({
        usage: {
          status: { type: 'Installed' },
          providers: [],
        },
      }),
    })
    setHandler('usage_snapshot', () => fixture.view.usage)
    render(App)
    const button = await waitFor(() => usageButton())

    await fireEvent.click(button)
    const dialog = usageDialog()
    await fireEvent.click(within(dialog).getByRole('button', { name: headerWords.close }))

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(button.getAttribute('aria-pressed')).toBe('false')
    await waitFor(() => expect(document.activeElement).toBe(button))
    expect(composer()).toBeTruthy()
  })
})

describe('the status panel beside the chat (status-panel S1-S3, S11)', () => {
  it('keeps the chat and an open profile modal when an agent drawer opens (S1-S2)', async () => {
    const fixture = serveSidebar({
      view: withPanel({ helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }) }),
    })
    render(App)
    await waitFor(() => profileButton())
    await fireEvent.click(profileButton())
    expect(profileDialog()).toBeTruthy()
    expect(panelAside()).toBeTruthy()

    await fireEvent.click(within(panelAside()).getByRole('button', { name: /explore/ }))

    fixture.view = withPanel({
      helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
      selected_helper: 'h1',
      helper_thread: helperThread({ id: 'h1' }),
    })
    fixture.push()

    // Each surface keeps its own state: the drawer joins the chat and the modal.
    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))
    expect(profileDialog()).toBeTruthy()
    expect(profileButton().getAttribute('aria-pressed')).toBe('true')
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    expect(composer()).toBeTruthy()
  })

  it('offers resize handles for the sidebar, the status panel and an open agent thread', async () => {
    const fixture = serveSidebar({
      view: withPanel({ helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }) }),
    })
    render(App)
    await waitFor(() => panelAside())

    expect(screen.getByRole('separator', { name: 'Resize sidebar' })).toBeTruthy()
    expect(screen.getByRole('separator', { name: 'Resize status panel' })).toBeTruthy()
    expect(screen.queryByRole('separator', { name: 'Resize agent thread' })).toBeNull()

    fixture.view = withPanel({
      helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
      selected_helper: 'h1',
      helper_thread: helperThread({ id: 'h1' }),
    })
    fixture.push()
    expect(await screen.findByRole('separator', { name: 'Resize agent thread' })).toBeTruthy()

    await fireEvent.click(panelToggle())
    await waitFor(() =>
      expect(screen.queryByRole('separator', { name: 'Resize status panel' })).toBeNull(),
    )
    fixture.view = withPanel({
      helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
      selected_helper: null,
      helper_thread: null,
    })
    fixture.push()
    await waitFor(() =>
      expect(screen.queryByRole('separator', { name: 'Resize agent thread' })).toBeNull(),
    )
  })

  it('starts open on the Agents tab while a chat is in the foreground, and folds and reopens (S3)', async () => {
    serveSidebar({ view: withPanel() })
    render(App)
    const toggle = await waitFor(() => panelToggle())
    expect(toggle.getAttribute('aria-pressed')).toBe('true')
    const aside = panelAside()
    expect(aside.getAttribute('aria-label')).toBe(panelWords.label)
    const list = within(aside).getByRole('tablist', { name: panelWords.tabsLabel })
    expect(within(list).getAllByRole('tab')).toHaveLength(5)
    expect(within(list).getByRole('tab', { name: /^Changes 2/ })).toBeTruthy()
    expect(
      within(list).getByRole('tab', { name: new RegExp(`^${panelWords.tabs.agents}`) }).getAttribute('aria-selected'),
    ).toBe('true')

    await fireEvent.click(toggle)

    expect(toggle.getAttribute('aria-pressed')).toBe('false')
    expect(screen.queryByRole('complementary', { name: panelWords.label })).toBeNull()

    await fireEvent.click(toggle)

    expect(toggle.getAttribute('aria-pressed')).toBe('true')
    expect(within(panelAside()).getByRole('tablist', { name: panelWords.tabsLabel })).toBeTruthy()
  })

  it('moves the running agents count onto the panel icon, drawn open or closed (S11)', async () => {
    const fixture = serveSidebar({ view: open() })
    render(App)

    const toggle = await waitFor(() =>
      screen.getByRole('button', { name: headerWords.panelToggle + ', 1 agent working' }),
    )
    expect(toggle.getAttribute('aria-pressed')).toBe('true')
    expect(panelAside()).toBeTruthy()
    expect(toggle.querySelector('.sp-count')?.textContent).toBe('1')

    // Open or folded, the badge is there: it reports the chat, not the aside.
    await fireEvent.click(toggle)
    expect(toggle.getAttribute('aria-pressed')).toBe('false')
    expect(screen.queryByRole('complementary', { name: panelWords.label })).toBeNull()
    expect(toggle.querySelector('.sp-count')?.textContent).toBe('1')

    // Nothing runs any more: the badge goes and the name loses the count.
    fixture.view = open({ helpers: helpersPanel([helperRow('h1')], { running: 0 }) })
    fixture.push()

    await waitFor(() => expect(panelToggle().querySelector('.sp-count')).toBeNull())
  })

  it('opens an agent thread in a lateral drawer while the chat stays visible and usable (S1-S2)', async () => {
    const fixture = serveSidebar({
      view: withPanel({ helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }) }),
    })
    render(App)
    await waitFor(() => profileButton())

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

    // The thread draws in its own side drawer, not as a modal and not in place
    // of the chat: the chat, its composer and the panel all stay there.
    const drawer = await waitFor(() => threadDrawer())
    expect(drawer.getAttribute('aria-modal')).toBeNull()
    expect(within(drawer).getByRole('heading', { name: threadWords.threadLabel })).toBeTruthy()
    expect(within(drawer).getByRole('button', { name: threadWords.closeThread })).toBeTruthy()
    expect(within(drawer).getByRole('region', { name: threadWords.threadLabel })).toBeTruthy()
    expect(screen.getByText('Reading the crate.')).toBeTruthy()
    expect(panelAside()).toBeTruthy()
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    const box = composer() as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'still typing while the agent works' } })
    expect(box.value).toBe('still typing while the agent works')
  })

  it('closes the drawer from its close control and leaves the focus on its card (S2)', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1' }),
      }),
    })
    render(App)
    await waitFor(() => profileButton())
    const drawer = await waitFor(() => threadDrawer())

    await fireEvent.click(within(drawer).getByRole('button', { name: threadWords.closeThread }))

    expect(fixture.intents()).toContainEqual({ type: 'CloseHelper' })
    expect(document.activeElement).toBe(
      within(panelAside()).getByRole('button', { name: /explore/ }),
    )
  })

  it('returns focus to the header panel toggle when the drawer closes with its panel folded (S2)', async () => {
    const helpers = helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 })
    const fixture = serveSidebar({ view: withPanel({ helpers }) })
    render(App)
    await waitFor(() => profileButton())
    // Fold the panel first; a drawer opened afterwards has no card to land on.
    await fireEvent.click(panelToggle())
    expect(screen.queryByRole('complementary', { name: panelWords.label })).toBeNull()

    fixture.view = withPanel({
      helpers,
      selected_helper: 'h1',
      helper_thread: helperThread({ id: 'h1' }),
    })
    fixture.push()
    const drawer = await waitFor(() => threadDrawer())

    await fireEvent.click(within(drawer).getByRole('button', { name: threadWords.closeThread }))

    expect(fixture.intents()).toContainEqual({ type: 'CloseHelper' })
    expect(document.activeElement).toBe(panelToggle())
  })

  it('lets an open view modal own Escape before the drawer (S1-S2)', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1' }),
      }),
    })
    render(App)
    await waitFor(() => profileButton())
    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))
    await fireEvent.click(usageButton())
    expect(usageDialog()).toBeTruthy()

    await fireEvent.keyDown(document.body, { key: 'Escape' })

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(threadDrawer()).toBeTruthy()
    expect(intentTypes(fixture.intents())).not.toContain('CloseHelper')

    // The drawer's own Escape comes next, once the modal is gone.
    await fireEvent.keyDown(document.body, { key: 'Escape' })
    expect(fixture.intents()).toContainEqual({ type: 'CloseHelper' })
  })

  it('toggles the thread with its own card, and goes back on a second click (S12)', async () => {
    const helpers = helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 })
    const fixture = serveSidebar({ view: withPanel({ helpers }) })
    render(App)
    await waitFor(() => profileButton())

    const card = within(panelAside()).getByRole('button', { name: /explore/ })
    expect(card.getAttribute('aria-pressed')).toBe('false')

    await fireEvent.click(card)
    fixture.view = withPanel({
      helpers,
      selected_helper: 'h1',
      helper_thread: helperThread({ id: 'h1' }),
    })
    fixture.push()

    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))
    // The card of the open agent is pressed while its thread is the view.
    expect(within(panelAside()).getByRole('button', { name: /explore/ }).getAttribute('aria-pressed')).toBe('true')

    await fireEvent.click(within(panelAside()).getByRole('button', { name: /explore/ }))

    // One selection, then iced's CloseHelper: the same card opens and closes.
    expect(intentTypes(fixture.intents()).filter((type) => type === 'SelectHelper')).toHaveLength(1)
    expect(fixture.intents().at(-1)).toEqual({ type: 'CloseHelper' })

    fixture.view = withPanel({ helpers })
    fixture.push()

    await waitFor(() => expect(composer()).toBeTruthy())
    expect(screen.queryByRole('region', { name: threadWords.threadLabel })).toBeNull()
  })

  it('draws no back arrow in the thread: the card is the switch (S12)', async () => {
    serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1' }),
      }),
    })
    render(App)

    const region = await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))

    expect(within(region).queryByRole('button', { name: /back to chat|volver al chat/i })).toBeNull()
    expect(region.querySelector('.back')).toBeNull()
  })

  it('closes the thread on Escape, and leaves the focus on its card (S12)', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1' }),
      }),
    })
    render(App)
    await waitFor(() => profileButton())
    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))

    await fireEvent.keyDown(document.body, { key: 'Escape' })

    expect(fixture.intents()).toContainEqual({ type: 'CloseHelper' })
    // The pressed card is the landing spot: no focus is left on <body>.
    expect(document.activeElement).toBe(within(panelAside()).getByRole('button', { name: /explore/ }))
  })

  it('yields Escape to an open dialog and to a text field (S12)', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1' }),
      }),
    })
    render(App)
    await waitFor(() => profileButton())
    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))

    // A dialog owns Escape: the thread stays where it is (the header's guard).
    const dialog = document.createElement('div')
    dialog.setAttribute('role', 'dialog')
    document.body.append(dialog)
    await fireEvent.keyDown(dialog, { key: 'Escape' })
    expect(intentTypes(fixture.intents())).not.toContain('CloseHelper')
    dialog.remove()

    // A text field keeps its own Escape: typing is never thrown away by this.
    const field = document.createElement('input')
    document.body.append(field)
    await fireEvent.keyDown(field, { key: 'Escape' })
    expect(intentTypes(fixture.intents())).not.toContain('CloseHelper')
    field.remove()

    // With neither in the way the thread closes.
    await fireEvent.keyDown(document.body, { key: 'Escape' })
    expect(fixture.intents()).toContainEqual({ type: 'CloseHelper' })
  })

  it('draws the agent own total in the thread, the very number its card shows (S12)', async () => {
    // One frozen clock for both: the card and the thread read the child's own
    // startedAt, so they can only ever say one number.
    const now = Date.now()
    const spy = vi.spyOn(Date, 'now').mockReturnValue(now)
    try {
      serveSidebar({
        view: withPanel({
          helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
          selected_helper: 'h1',
          helper_thread: helperThread({ id: 'h1' }),
          panel: panelView({ agents: [agentClock('h1', { started_at: now - 88_000 })] }),
        }),
      })
      render(App)
      await waitFor(() => profileButton())
      const region = await waitFor(() =>
        screen.getByRole('region', { name: threadWords.threadLabel }),
      )

      const card = within(panelAside()).getByRole('button', { name: /explore/ })
      expect(card.textContent).toContain('1m 28s')
      const line = region.querySelector('.ht-work') as HTMLElement
      expect(line).toBeTruthy()
      expect(line.textContent).toContain('1m 28s')
    } finally {
      spy.mockRestore()
    }
  })

  it('closes the thread when the panel is hidden (S12)', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1' }),
      }),
    })
    render(App)
    await waitFor(() => profileButton())
    await waitFor(() => screen.getByRole('region', { name: threadWords.threadLabel }))

    // The panel's own icon: hiding the aside takes its open thread with it.
    await fireEvent.click(panelToggle())

    expect(fixture.intents()).toContainEqual({ type: 'CloseHelper' })
    expect(panelToggle().getAttribute('aria-pressed')).toBe('false')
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

    fixture.view = withPanel()
    fixture.push()

    await waitFor(() => expect(within(panelAside()).getByRole('tab', { name: /^Changes 2/ })).toBeTruthy())
  })
})

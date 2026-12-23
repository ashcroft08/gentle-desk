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
import { changesView, jobView, jobsView, panelView } from './test-support/panel'
import { chatCopy } from './chat/copy'
import { panelCopy } from './panel/copy'
import { profileCopy } from './profile/copy'
import { agentsCopy } from './panel/agents-copy'
import App from './App.svelte'

vi.mock('@tauri-apps/api/core', () => import('./test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('./test-support/tauri-mock').then((m) => m.eventModule()))

/** The header's own words (S11). */
const headerWords = chatCopy('en')

/** The status panel's own words. */
const panelWords = panelCopy('en')
const agentsWords = agentsCopy('en')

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

/** The right rail's panel toggle (the arrow, shell-rail-pickers-modal T5). */
function panelToggle(): HTMLElement {
  const el = document.querySelector('[data-rail="panel"]')
  if (!(el instanceof HTMLElement)) throw new Error('no panel rail button')
  return el
}

/** The right rail's Agents button: it opens the Agents modal. */
function agentsRail(): HTMLElement {
  const el = document.querySelector('[data-rail="agents"]')
  if (!(el instanceof HTMLElement)) throw new Error('no Agents rail button')
  return el
}

/** The Agents modal over the chat. */
function agentsDialog(): HTMLElement {
  return screen.getByRole('dialog', { name: agentsWords.title })
}

/** Opens the Agents modal from the rail and clicks an agent to its activity tab. */
async function openActivityFromModal(agent = 'explore'): Promise<void> {
  await fireEvent.click(agentsRail())
  const dialog = await waitFor(() => agentsDialog())
  await fireEvent.click(within(dialog).getByRole('button', { name: new RegExp(agent) }))
}

/** The status panel beside the chat, holding the view the rail picked. */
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

  it('keeps the chat header minimal and moves the view buttons to the right rail', async () => {
    serveSidebar({ view: open() })

    render(App)

    await waitFor(() => expect(profileButton()).toBeTruthy())
    const header = screen.getByRole('button', { name: 'Toggle sidebar' }).closest('header')
    if (header === null) throw new Error('the sidebar toggle is not in the chat header')
    expect(within(header).queryByRole('tablist')).toBeNull()
    expect(within(header).queryByRole('button', { name: headerWords.profileToggle })).toBeNull()
    expect(within(header).queryByRole('button', { name: headerWords.usageToggle })).toBeNull()
    const rail = profileButton().closest('nav')
    if (rail === null) throw new Error('the view buttons are not in the right rail')
    expect(within(rail).getByRole('button', { name: headerWords.profileToggle })).toBe(profileButton())
    expect(within(rail).getByRole('button', { name: headerWords.usageToggle })).toBe(usageButton())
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


  it('starts open on the Files view (Cambios), switches views from the rail, and folds and reopens (S3)', async () => {
    serveSidebar({ view: withPanel() })
    render(App)
    const toggle = await waitFor(() => panelToggle())
    expect(toggle.getAttribute('aria-pressed')).toBe('true')
    const aside = panelAside()
    expect(aside.getAttribute('aria-label')).toBe(panelWords.label)
    // The rail owns the tab choice, so the aside draws no tablist.
    expect(within(aside).queryByRole('tablist')).toBeNull()
    expect(aside.querySelector('.changes')).not.toBeNull()
    expect(document.querySelector('[data-rail="files"]')?.getAttribute('aria-pressed')).toBe('true')

    expect(document.querySelector('[data-rail="review"]')).toBeNull()
    expect(screen.queryByRole('button', { name: 'Review' })).toBeNull()
    await fireEvent.click(document.querySelector('[data-rail="tasks"]') as HTMLElement)
    expect(document.querySelector('[data-rail="tasks"]')?.getAttribute('aria-pressed')).toBe('true')
    expect(panelAside().querySelector('.sp-body:not([hidden]) .changes')).toBeNull()

    await fireEvent.click(toggle)

    expect(toggle.getAttribute('aria-pressed')).toBe('false')
    expect(screen.queryByRole('complementary', { name: panelWords.label })).toBeNull()

    await fireEvent.click(toggle)

    expect(toggle.getAttribute('aria-pressed')).toBe('true')
    expect(panelAside().querySelector('.sp-body:not([hidden]) .changes')).toBeNull()
  })

  it('shows the running helpers in the status row chip and opens the Agents modal from the rail', async () => {
    const fixture = serveSidebar({ view: open() })
    render(App)

    await waitFor(() => expect(screen.getByRole('button', { name: /Helpers/ })).toBeTruthy())
    expect(document.querySelector('.work-chips')?.textContent).toContain('1/1')
    expect(agentsRail().getAttribute('aria-haspopup')).toBe('dialog')
    expect(agentsRail().getAttribute('aria-expanded')).toBe('false')

    await fireEvent.click(agentsRail())
    expect(agentsRail().getAttribute('aria-expanded')).toBe('true')
    expect(agentsDialog()).toBeTruthy()
    expect(within(agentsDialog()).getByRole('button', { name: /explore/ })).toBeTruthy()

    // Nothing runs any more: the chip drops its running tally.
    fixture.view = open({ helpers: helpersPanel([helperRow('h1')], { running: 0 }) })
    fixture.push()
    await waitFor(() => expect(document.querySelector('.work-chips')?.textContent).toContain('0/1'))
  })












  it('opens an agent\'s activity inside the Agents modal with no lateral drawer, from the row and the helpers chip', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore', title: 'Inventory of sidebar modules' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1', items: [saidItem('Reading the crate.')] }),
      }),
    })
    render(App)
    await waitFor(() => agentsRail())

    await openActivityFromModal('explore')
    const dialog = agentsDialog()
    expect(within(dialog).getByRole('tab', { name: agentsWords.tabs.activity }).getAttribute('aria-selected')).toBe('true')
    expect(within(dialog).getByRole('region', { name: agentsWords.activity })).toBeTruthy()
    expect(within(dialog).getByText('Reading the crate.')).toBeTruthy()
    expect(fixture.intents()).toContainEqual({ type: 'SelectHelper', data: { helper_id: 'h1' } })
    expect(document.querySelector('.thread-drawer')).toBeNull()
    expect(screen.queryByRole('complementary', { name: 'Agent thread' })).toBeNull()
  })

  it('opens the Actividad tab from a helper in the composer helpers popover', async () => {
    const fixture = serveSidebar({
      view: withPanel({
        helpers: helpersPanel([helperRow('h1', { agent: 'explore', title: 'Inventory of sidebar modules' })], { running: 1 }),
        selected_helper: 'h1',
        helper_thread: helperThread({ id: 'h1', items: [saidItem('Reading the crate.')] }),
      }),
    })
    render(App)
    await fireEvent.click(await waitFor(() => screen.getByRole('button', { name: /Helpers/ })))
    const pop = await screen.findByRole('dialog', { name: 'Helpers' })
    await fireEvent.click(within(pop).getByRole('button', { name: /Inventory of sidebar modules/ }))
    const dialog = await waitFor(() => agentsDialog())
    expect(within(dialog).getByRole('tab', { name: agentsWords.tabs.activity }).getAttribute('aria-selected')).toBe('true')
    expect(within(dialog).getByText('Reading the crate.')).toBeTruthy()
    expect(document.querySelector('.thread-drawer')).toBeNull()
    expect(fixture.intents()).toContainEqual({ type: 'SelectHelper', data: { helper_id: 'h1' } })
  })

  it('lists only running jobs in the popover and cancels without opening the modal (S1-S3)', async () => {
    const running = jobView('j1', {
      label: 'prueba job 5 segundos',
      status: 'running',
      started_at: 1_000,
      ended_at: null,
      exit_code: null,
    })
    const finished = jobView('j2', {
      label: 'finished job',
      status: 'exited',
      started_at: 1_000,
      ended_at: 2_000,
      exit_code: 0,
    })
    const fixture = serveSidebar({
      view: open({
        panel: panelView({ jobs: jobsView([running, finished]), jobs_can_cancel: true }),
      }),
    })
    setHandler('cancel_job', () => ({ ...running, status: 'stopped', ended_at: 2_000 }))
    render(App)
    await waitFor(() => expect(screen.getByRole('button', { name: /Background jobs/ })).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    const pop = await screen.findByRole('dialog', { name: 'Background jobs' })
    expect(pop.textContent).toContain('prueba job 5 segundos')
    expect(pop.textContent).not.toContain('finished job')
    await fireEvent.click(within(pop).getByRole('button', { name: 'Stop job' }))
    await waitFor(() => expect(handlerArgs('cancel_job')).toEqual([{ jobId: 'j1', chatId: null }]))

    // No modal, no job output poll: the popover is the jobs surface (S1-S2).
    expect(screen.queryByRole('dialog', { name: 'Agents' })).toBeNull()
    expect(fixture.intents().some((intent) => intent.type === 'ReadJobOutput')).toBe(false)
    expect(screen.getByRole('dialog', { name: 'Background jobs' })).toBeTruthy()
  })

  it('keeps the panel open across a push that moves no panel slice (S8)', async () => {
    // A push that moves no panel slice leaves the aside as it is: the panel is the
    // chat's own state, and a chat switch draws the new one (S8).
    const fixture = serveSidebar({ view: withPanel() })
    render(App)
    await waitFor(() => profileButton())

    fixture.view = withPanel()
    fixture.push()

    await waitFor(() => expect(panelAside().querySelector('.changes')).not.toBeNull())
  })
})

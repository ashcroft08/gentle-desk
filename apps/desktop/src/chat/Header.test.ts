// The chat header, one test per rule: it names the open chat, the whole title is
// there for whoever asks (a hover, a screen reader) even when CSS cuts it short,
// it carries the pencil that renames the chat in place (chat-chrome-helpers S2),
// and - since status-panel S11 - it holds ICON BUTTONS only: the sidebar toggle,
// the Perfil button (pressed while that view replaces the chat), a hairline, and
// the panel toggle, whose badge and whose own name carry how many agents run.
// The Chat | Agents | Perfil tablist is gone, so no tab exists to walk.

import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import Header from './Header.svelte'
import SOURCE from './Header.svelte?raw'
import { RENAME_WHY_ID, chatCopy, panelToggleName } from './copy'

afterEach(cleanup)

/** The pencil the header draws: its accessible name is the tooltip's own. */
function pencil(): HTMLElement {
  return screen.getByRole('button', { name: 'Rename chat' })
}

/** The inline rename field the pencil opens. */
function field(): HTMLElement {
  return screen.getByRole('textbox', { name: 'Chat name' })
}

/** The Perfil button of the header (S11): a person glyph, never a tab. */
function profile(): HTMLElement {
  return screen.getByRole('button', { name: chatCopy('en').profileToggle })
}

/** The Usage button of the header (header-usage S1): a gauge, never a tab. */
function usage(): HTMLElement {
  return screen.getByRole('button', { name: chatCopy('en').usageToggle })
}

/** The status panel's toggle. */
function panelToggle(): HTMLElement {
  return screen.getByRole('button', { name: chatCopy('en').panelToggle })
}

/** The header's own sheet, without the prose that explains it. */
const SHEET = SOURCE.slice(SOURCE.indexOf('<style>'), SOURCE.indexOf('</style>'))

describe('Header', () => {
  it('names the open chat by its title', () => {
    render(Header, { props: { title: 'Tauri skeleton: window and bridge' } })

    expect(screen.getByRole('heading', { name: 'Tauri skeleton: window and bridge' })).toBeTruthy()
  })

  it('keeps the whole title readable when the width cuts it short', () => {
    const title = 'A title long enough that the header has to cut it short on a narrow window'
    render(Header, { props: { title } })

    const heading = screen.getByRole('heading')
    // Truncation is a drawing decision: the text itself and the tooltip keep the
    // session's full name.
    expect(heading.textContent).toBe(title)
    expect(heading.getAttribute('title')).toBe(title)
  })

  it('draws icon buttons only: no tablist and no tab (S11)', () => {
    render(Header, { props: { title: 'Idle one' } })

    expect(screen.queryByRole('tablist')).toBeNull()
    expect(screen.queryByRole('tab')).toBeNull()
    // The row's five controls: sidebar toggle, pencil, Usage, Perfil, panel toggle.
    expect(screen.getAllByRole('button')).toHaveLength(5)
    expect(usage()).toBeTruthy()
    expect(profile()).toBeTruthy()
    expect(panelToggle()).toBeTruthy()
  })

  it('keeps the artboard order: sidebar, title, Usage, Perfil, a hairline, the panel (S11, S1)', () => {
    render(Header, { props: { title: 'Idle one' } })

    const children = [...screen.getByRole('banner').children]
    expect(children[0].getAttribute('aria-label')).toBe('Toggle sidebar')
    expect(children[1].tagName).toBe('H1')
    // The right edge: Usage, the Perfil icon, the separator, the panel's icon last.
    expect(children.at(-1)?.getAttribute('aria-label')).toBe(chatCopy('en').panelToggle)
    expect(children.at(-2)?.getAttribute('aria-hidden')).toBe('true')
    expect(children.at(-3)?.getAttribute('aria-label')).toBe(chatCopy('en').profileToggle)
    expect(children.at(-4)?.getAttribute('aria-label')).toBe(chatCopy('en').usageToggle)
    // The one flexible spacer sits right before them, so the title gives way.
    expect(children.at(-5)?.classList.contains('sp')).toBe(true)
  })

  it('draws the Usage button unpressed while the chat is the view (S1)', () => {
    render(Header, { props: { title: 'Idle one' } })

    const button = usage()
    expect(button.getAttribute('aria-pressed')).toBe('false')
    expect(button.getAttribute('data-tip')).toBe('Usage')
    expect(button.querySelector('svg')).toBeTruthy()
  })

  it('reports the Usage button the user pressed and never its own state (S1)', async () => {
    const onToggleUsage = vi.fn()
    render(Header, { props: { title: 'Idle one', onToggleUsage } })

    await fireEvent.click(usage())

    expect(onToggleUsage).toHaveBeenCalledTimes(1)
    // The shell owns which view replaces the chat, so nothing moved here.
    expect(usage().getAttribute('aria-pressed')).toBe('false')
  })

  it('presses the Usage button while that view replaces the chat, tipped with the way back (S1)', () => {
    render(Header, { props: { title: 'Idle one', usageOpen: true } })

    const button = usage()
    expect(button.getAttribute('aria-pressed')).toBe('true')
    expect(button.getAttribute('data-tip')).toBe(chatCopy('en').usageBack)
  })

  it('returns to the chat on Escape while the usage view is open, focus and all (S1)', async () => {
    const onToggleUsage = vi.fn()
    render(Header, { props: { title: 'Idle one', usageOpen: true, onToggleUsage } })

    await fireEvent.keyDown(document.body, { key: 'Escape' })

    expect(onToggleUsage).toHaveBeenCalledTimes(1)
    // The control the key stood for holds the focus once the view is gone.
    expect(document.activeElement).toBe(usage())
  })

  it('leaves Escape to a dialog that is open while the usage view is open (S1)', async () => {
    const onToggleUsage = vi.fn()
    render(Header, { props: { title: 'Idle one', usageOpen: true, onToggleUsage } })
    const dialog = document.createElement('div')
    dialog.setAttribute('role', 'dialog')
    document.body.append(dialog)
    try {
      await fireEvent.keyDown(document.body, { key: 'Escape' })
    } finally {
      dialog.remove()
    }

    expect(onToggleUsage).not.toHaveBeenCalled()
  })

  it('draws the Perfil button unpressed while the chat is the view (S11)', () => {
    render(Header, { props: { title: 'Idle one' } })

    const button = profile()
    expect(button.getAttribute('aria-pressed')).toBe('false')
    expect(button.getAttribute('data-tip')).toBe('Profile')
  })

  it('reports the Perfil button the user pressed and never its own state (S11)', async () => {
    const onToggleProfile = vi.fn()
    render(Header, { props: { title: 'Idle one', onToggleProfile } })

    await fireEvent.click(profile())

    expect(onToggleProfile).toHaveBeenCalledTimes(1)
    // The shell owns which view replaces the chat, so nothing moved here.
    expect(profile().getAttribute('aria-pressed')).toBe('false')
  })

  it('presses the Perfil button while that view replaces the chat, tipped with the way back (S11)', () => {
    render(Header, { props: { title: 'Idle one', profileOpen: true } })

    const button = profile()
    expect(button.getAttribute('aria-pressed')).toBe('true')
    expect(button.getAttribute('data-tip')).toBe(chatCopy('en').profileBack)
  })

  it('returns to the chat on Escape while the profile view is open, focus and all (S11)', async () => {
    const onToggleProfile = vi.fn()
    render(Header, { props: { title: 'Idle one', profileOpen: true, onToggleProfile } })

    await fireEvent.keyDown(document.body, { key: 'Escape' })

    expect(onToggleProfile).toHaveBeenCalledTimes(1)
    // The control the key stood for holds the focus once the view is gone.
    expect(document.activeElement).toBe(profile())
  })

  it('leaves Escape alone while the chat is the view', async () => {
    const onToggleProfile = vi.fn()
    render(Header, { props: { title: 'Idle one', onToggleProfile } })

    await fireEvent.keyDown(document.body, { key: 'Escape' })

    expect(onToggleProfile).not.toHaveBeenCalled()
  })

  it('leaves Escape to a dialog that is open (S11)', async () => {
    const onToggleProfile = vi.fn()
    render(Header, { props: { title: 'Idle one', profileOpen: true, onToggleProfile } })
    // A dialog brings its own Escape: the key closes it, never the view under it.
    const dialog = document.createElement('div')
    dialog.setAttribute('role', 'dialog')
    document.body.append(dialog)
    try {
      await fireEvent.keyDown(document.body, { key: 'Escape' })
    } finally {
      dialog.remove()
    }

    expect(onToggleProfile).not.toHaveBeenCalled()
  })

  it('carries the sidebar toggle, expanded by default (responsive-sidebar S1)', () => {
    render(Header, { props: { title: 'Idle one' } })
    const toggle = screen.getByRole('button', { name: 'Toggle sidebar' })
    expect(toggle.getAttribute('aria-expanded')).toBe('true')
  })

  it('the toggle reports the collapsed state and fires the toggle (S1)', async () => {
    const onToggleSidebar = vi.fn()
    render(Header, { props: { title: 'Idle one', collapsed: true, onToggleSidebar } })
    const toggle = screen.getByRole('button', { name: 'Toggle sidebar' })
    expect(toggle.getAttribute('aria-expanded')).toBe('false')
    await fireEvent.click(toggle)
    expect(onToggleSidebar).toHaveBeenCalledTimes(1)
  })

  it('names the pencil and its tooltip together', () => {
    render(Header, { props: { title: 'Idle one' } })

    expect(pencil().getAttribute('data-tip')).toBe('Rename chat')
  })

  it('hides the pencil alone at rest, so the header icons are always drawn (S11)', () => {
    // The artboard's row shows every icon button; only the pencil waits for the
    // pointer or the keyboard, so the title line reads clean.
    expect(SHEET).not.toMatch(/button\.ic\s*\{[^}]*opacity:\s*0/)
    expect(SHEET).toMatch(/button\.ic\.rn-pencil\s*\{[^}]*opacity:\s*0/)
  })

  it('opens the inline rename holding the title, ready to type (S2)', async () => {
    render(Header, { props: { title: 'Idle one' } })

    await fireEvent.click(pencil())

    const input = field()
    expect((input as HTMLInputElement).value).toBe('Idle one')
    await vi.waitFor(() => expect(document.activeElement).toBe(input))
    expect(screen.queryByRole('heading')).toBeNull()
  })

  it('commits the typed name on Enter, trimmed', async () => {
    const onRename = vi.fn()
    render(Header, { props: { title: 'Idle one', onRename } })
    await fireEvent.click(pencil())

    const input = field()
    await fireEvent.input(input, { target: { value: '  Season two  ' } })
    await fireEvent.keyDown(input, { key: 'Enter' })

    expect(onRename).toHaveBeenCalledWith('Season two')
    // The input is gone and the title is the header's again.
    expect(screen.queryByRole('textbox', { name: 'Chat name' })).toBeNull()
    expect(screen.getByRole('heading')).toBeTruthy()
  })

  it('cancels on Escape and renames nothing', async () => {
    const onRename = vi.fn()
    const onToggleProfile = vi.fn()
    render(Header, { props: { title: 'Idle one', onRename, profileOpen: true, onToggleProfile } })
    await fireEvent.click(pencil())

    const input = field()
    await fireEvent.input(input, { target: { value: 'Never sent' } })
    await fireEvent.keyDown(input, { key: 'Escape' })

    expect(onRename).not.toHaveBeenCalled()
    expect(screen.queryByRole('textbox', { name: 'Chat name' })).toBeNull()
    expect(screen.getByRole('heading', { name: 'Idle one' })).toBeTruthy()
    // The field's own Escape stops there: the view is not left as well.
    expect(onToggleProfile).not.toHaveBeenCalled()
  })

  it('commits when the field loses the focus (S2)', async () => {
    const onRename = vi.fn()
    render(Header, { props: { title: 'Idle one', onRename } })
    await fireEvent.click(pencil())

    const input = field()
    await fireEvent.input(input, { target: { value: 'Season three' } })
    await fireEvent.blur(input)

    expect(onRename).toHaveBeenCalledWith('Season three')
    expect(screen.queryByRole('textbox', { name: 'Chat name' })).toBeNull()
  })

  it('sends nothing when the name did not change', async () => {
    const onRename = vi.fn()
    render(Header, { props: { title: 'Idle one', onRename } })
    await fireEvent.click(pencil())

    await fireEvent.keyDown(field(), { key: 'Enter' })

    expect(onRename).not.toHaveBeenCalled()
  })

  it('says why the pencil cannot rename while no chat is open, and opens nothing', async () => {
    const onRename = vi.fn()
    render(Header, { props: { title: '', canRename: false, onRename } })

    // The house's disabled control: `aria-disabled`, still in the tab order, and
    // described by the line that says why (the states board's rule).
    expect(pencil().getAttribute('aria-disabled')).toBe('true')
    expect(pencil().getAttribute('aria-describedby')).toBe(RENAME_WHY_ID)
    expect(screen.getByText(chatCopy('en').renameReason).id).toBe(RENAME_WHY_ID)

    pencil().focus()
    await fireEvent.click(pencil())

    // No field opens, so no name can be committed and dropped on the way out.
    expect(screen.queryByRole('textbox', { name: 'Chat name' })).toBeNull()
    expect(onRename).not.toHaveBeenCalled()
  })

  it('draws no reason and an enabled pencil while there is a chat to rename', () => {
    render(Header, { props: { title: 'Idle one' } })

    expect(document.getElementById(RENAME_WHY_ID)).toBeNull()
    expect(pencil().getAttribute('aria-disabled')).toBeNull()
    expect(pencil().getAttribute('aria-describedby')).toBeNull()
  })

  it('carries the status panel toggle, unpressed and outlined while it is folded (S3)', () => {
    render(Header, { props: { title: 'Idle one' } })

    const toggle = panelToggle()
    expect(toggle.getAttribute('aria-pressed')).toBe('false')
    expect(toggle.getAttribute('data-tip')).toBe(chatCopy('en').panelToggle)
    // The outline: the window and its right column's line, no painted column.
    expect(toggle.querySelector('rect')).toBeNull()
    expect(toggle.querySelectorAll('path')).toHaveLength(2)
  })

  it('paints the panel column while it is open, as the sidebar icon does (S3)', () => {
    render(Header, { props: { title: 'Idle one', panelOpen: true } })

    const toggle = panelToggle()
    expect(toggle.getAttribute('aria-pressed')).toBe('true')
    const painted = toggle.querySelectorAll('rect[fill="currentColor"]')
    expect(painted).toHaveLength(1)
    expect(painted[0].getAttribute('x')).toBe('15')
  })

  it('reports the toggle the user asked for and never its own state (S3)', async () => {
    const onTogglePanel = vi.fn()
    render(Header, { props: { title: 'Idle one', onTogglePanel } })

    await fireEvent.click(panelToggle())

    expect(onTogglePanel).toHaveBeenCalledTimes(1)
    // The shell owns whether the panel is open, so nothing moved here.
    expect(panelToggle().getAttribute('aria-pressed')).toBe('false')
  })

  it('draws no badge and names the panel alone while no agent runs (S11)', () => {
    render(Header, { props: { title: 'Idle one', running: 0 } })

    expect(panelToggle().querySelector('.sp-count')).toBeNull()
    expect(panelToggle().textContent?.trim()).toBe('')
  })

  it('moves the running count onto the panel icon, in its badge and its name (S11)', () => {
    render(Header, { props: { title: 'Busy one', running: 2 } })

    const toggle = screen.getByRole('button', { name: 'Status panel, 2 agents working' })
    const badge = toggle.querySelector('.sp-count')
    expect(badge?.textContent).toBe('2')
    // The count is already in the button's name, so the badge is the picture.
    expect(badge?.getAttribute('aria-hidden')).toBe('true')
    expect(panelToggleName(chatCopy('en'), 2)).toBe('Status panel, 2 agents working')
  })

  it('keeps the badge whether the panel is folded or drawn (S11)', () => {
    render(Header, { props: { title: 'Busy one', running: 1, panelOpen: true } })

    const toggle = screen.getByRole('button', { name: 'Status panel, 1 agent working' })
    expect(toggle.getAttribute('aria-pressed')).toBe('true')
    expect(toggle.querySelector('.sp-count')?.textContent).toBe('1')
  })
})

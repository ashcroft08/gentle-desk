// One profile's actions menu (profile-management T3, S5; T6a, L17, L22, L23,
// L26, L27): the `...` beside its name, filtered by what the profile already is -
// no "Use in this chat" on the card this chat runs, no "Use as default..." on the
// profile that already is the default - with every item's explanation as its own
// tooltip, and every apply acting on THAT profile.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
import { chatProfile } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { profileCopy } from './copy'
import ProfileMenu from './ProfileMenu.svelte'
import RAW from './ProfileMenu.svelte?raw'
import { APP_CSS } from '../styles/sheet'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = profileCopy('en')

/**
 * The component's own sheet, without the prose that explains it. The menu is
 * portaled to the window, so jsdom lays it out nowhere; the rule that makes its
 * items a vertical list is read here as TEXT, the way `ProfileTip.test.ts` reads
 * its own - what the test checks in the DOM is the class the rule targets.
 */
const SHEET = RAW.slice(RAW.indexOf('<style>'), RAW.indexOf('</style>')).replace(
  /\/\*[\s\S]*?\*\//g,
  '',
)

/** The bodies of every rule whose selector is exactly `selector`. */
function bodies(selector: string): string[] {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const found = SHEET.matchAll(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`, 'g'))
  return [...found].map((each) => each[1])
}

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
})

/** The menu as one card draws it, for one profile of the fixture. */
function draw(over: { profile?: string; saving?: boolean; applying?: boolean; view?: Partial<ChatProfile> } = {}) {
  const view = chatProfile(over.view ?? {})
  const name = over.profile ?? 'team'
  const profile = view.profiles.find((each) => each.name === name)
  if (profile === undefined) throw new Error(`the fixture defines no ${name}`)
  return render(ProfileMenu, {
    props: {
      chatId: 'foreground_chat',
      profile,
      view,
      copy,
      saving: over.saving ?? false,
      applying: over.applying ?? false,
    },
  })
}

/** The trigger, by its own accessible name. */
function trigger(name = 'team'): HTMLElement {
  return screen.getByRole('button', { name: copy.actionsFor(name) })
}

/** Opens the menu the way the user opens it, and answers the card. */
async function open(name = 'team'): Promise<HTMLElement> {
  await fireEvent.click(trigger(name))
  return await screen.findByRole('menu', { name: copy.actionsFor(name) })
}

/** The item labels, in the order the menu draws them. */
function labels(menu: HTMLElement): (string | undefined)[] {
  return within(menu)
    .getAllByRole('menuitem')
    .map((item) => item.textContent?.trim())
}

describe('the per-profile actions menu', () => {
  it('is one quiet button that names the profile it acts on', () => {
    draw()

    expect(trigger().getAttribute('aria-haspopup')).toBe('menu')
    expect(trigger().getAttribute('aria-expanded')).toBe('false')
  })

  it('offers the five actions on a profile that is neither used nor the default', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    expect(labels(menu)).toEqual([
      copy.apply.useInChat,
      copy.useAsDefault,
      copy.rename,
      copy.duplicateAs('fast-copy'),
      copy.delete,
    ])
  })

  it('drops both apply items on the profile this chat uses and that is the default', async () => {
    draw({ profile: 'team' })
    const menu = await open('team')

    expect(labels(menu)).toEqual([copy.rename, copy.duplicateAs('team-copy'), copy.delete])
  })

  it('drops only "Use as default..." on the default this chat does not run', async () => {
    // The chat bound `fast`, so `team` is still the default but no longer in use.
    draw({ profile: 'team', view: { bound: 'fast', bound_from_session_file: true } })
    const menu = await open('team')

    expect(labels(menu)).toEqual([
      copy.apply.useInChat,
      copy.rename,
      copy.duplicateAs('team-copy'),
      copy.delete,
    ])
  })

  it('explains every item through its own description', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    const tips: Record<string, string> = {
      [copy.apply.useInChat]: copy.tipUseInChat,
      [copy.useAsDefault]: copy.tipMakeDefault,
      [copy.rename]: copy.tipRename,
      [copy.duplicateAs('fast-copy')]: copy.tipDuplicate,
      [copy.delete]: copy.tipDelete,
    }
    for (const [label, text] of Object.entries(tips)) {
      const item = within(menu).getByRole('menuitem', { name: label })
      const id = item.getAttribute('aria-describedby') ?? ''
      expect(document.getElementById(id)?.textContent).toBe(text)
    }
  })

  it('asks the shell to use THAT profile in this chat', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.apply.useInChat }))

    expect(handlerArgs('dispatch_intent')[0].intent).toEqual({
      type: 'ApplyChatProfile',
      data: { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
    })
  })

  it('asks the shell for the FULL default apply of THAT profile', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.useAsDefault }))

    expect(handlerArgs('dispatch_intent')[0].intent).toEqual({
      type: 'ApplyChatProfile',
      data: { chat_id: 'foreground_chat', profile: 'fast', mode: 'default', confirmation: null },
    })
  })

  it('opens no dialog for an apply: the child asks first, not this tab', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.useAsDefault }))

    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('opens the rename dialog for the profile it belongs to', async () => {
    draw()
    const menu = await open()

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.rename }))

    expect(await screen.findByRole('dialog')).toBeTruthy()
    expect(screen.getByText(copy.renameTitle('team'))).toBeTruthy()
  })

  it('opens the duplicate dialog on the name it suggested', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.duplicateAs('fast-copy') }))

    const field = (await screen.findByRole('textbox')) as HTMLInputElement
    expect(field.value).toBe('fast-copy')
  })

  it('opens the delete dialog with the neighbours of the profile it belongs to', async () => {
    // `fast` is the pinned one in the fixture and `team` is the default, so the
    // dialog of each says something different - which is the whole point of
    // reading them from the stores instead of guessing.
    draw({ profile: 'fast' })
    const menu = await open('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.delete }))

    expect(screen.getByText(copy.deleteTitle('fast'))).toBeTruthy()
    expect(screen.getByText(copy.deletePin('repo'))).toBeTruthy()
    expect(screen.queryByText(copy.deleteDefault)).toBeNull()
  })

  it('draws every action disabled while a write is in flight, and opens nothing', async () => {
    draw({ saving: true })

    expect((trigger() as HTMLButtonElement).disabled).toBe(true)
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('waits while an apply of this chat is in flight too', async () => {
    draw({ applying: true })

    expect((trigger() as HTMLButtonElement).disabled).toBe(true)
    expect(screen.queryByRole('menu')).toBeNull()
  })
})

// The maintainer's own window: the `...` menu drew its items as ONE HORIZONTAL ROW.
// The tooltip wrapper is an `inline-flex` box by default, and the menu's `:global`
// `display: block` could not beat the wrapper's scoped rule - so the wrapper is told
// through the property it reads instead, and both rules stay.
describe('the items are a vertical list', () => {
  it('hands every tooltip wrapper a block display through its own property', () => {
    const items = bodies(':global(.pvmitem)').join('\n')

    expect(items).toContain('--ptip-display: block')
    expect(items).toContain('display: block')
  })

  it('wraps every item it draws in the class that rule targets', async () => {
    draw({ profile: 'fast' })
    const menu = await open('fast')
    const entries = within(menu).getAllByRole('menuitem')

    expect(menu.querySelectorAll('.pvmitem')).toHaveLength(entries.length)
    for (const item of entries) expect(item.closest('.pvmitem')).not.toBeNull()
  })
})

// Perfil opens inside the shared view modal (app.css `.ovl`/`.dlg` at z-index
// 40/41). The menu is portaled to <body>, so a lower z-index left it painted
// behind the overlay: the `...` appeared to open nothing (maintainer's report:
// "los tres puntos ya no salen las opciones ... ni eliminar").
// jsdom lays nothing out, so the stacking order is read from the sheets.
describe('the menu draws above the Perfil modal it opens over', () => {
  function zIndexOf(ruleBody: string): number {
    const found = /z-index:\s*(\d+)/.exec(ruleBody)
    return Number(found?.[1] ?? NaN)
  }

  function firstRule(sheet: string, selector: string): string {
    const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
    return match?.[1] ?? ''
  }

  it('uses a z-index above the dialog overlay and card', () => {
    const menu = Math.max(...bodies(':global(.pvmenu)').map(zIndexOf))
    const modal = Math.max(
      zIndexOf(firstRule(APP_CSS, '.ovl')),
      zIndexOf(firstRule(APP_CSS, '.dlg')),
    )

    expect(Number.isFinite(modal)).toBe(true)
    expect(menu).toBeGreaterThan(modal)
  })
})

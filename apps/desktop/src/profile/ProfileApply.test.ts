// Apply actions on the redesigned tab (profile-management T6a, L17, L22, L23):
// "Use in this chat" and "Use as default..." live on the profile they act on -
// the card's foot and its `...` menu - and BOTH send THAT profile, never the one
// the chat happens to use. The full default apply asks the owner's confirmation
// (`apply_profile` mode `default`), and the tab draws the child's own answer to an
// apply that ran, verbatim.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
import { language, setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import PANEL_SOURCE from './ProfilePanel.svelte?raw'
import BODY_SOURCE from './ProfileBody.svelte?raw'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The tab's own words in English, read through the dictionary (D4). */
const copy = profileCopy('en')
const apply = copy.apply

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(over: { chatId?: string | null; view?: ChatProfile | null; active?: boolean } = {}) {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view: chatProfile(), active: true, ...over },
  })
}

/** The selected profile editor whose accessible label matches `name`. */
function body(name: RegExp): HTMLElement {
  const found = screen
    .getAllByRole('region')
    .find((node) => name.test(node.getAttribute('aria-label') ?? ''))
  if (found === undefined) throw new Error('no matching profile editor')
  return found
}

/** Selects the profile row that starts with `name` and answers its editor. */
async function open(name: RegExp): Promise<HTMLElement> {
  await fireEvent.click(screen.getByRole('button', { name: new RegExp(`^${name.source.replace('^', '')}(\\s|$)`) }))
  return body(name)
}

/** Opens the selected profile's kebab menu. */
async function menu(name: string): Promise<HTMLElement> {
  const words = profileCopy(language.current)
  await fireEvent.click(screen.getByRole('button', { name: words.actionsFor(name) }))
  return await screen.findByRole('menu', { name: words.actionsFor(name) })
}

/** Every apply the page asked the shell for, in order. */
function applies(): {
  chat_id: string
  profile: string
  mode: string
  confirmation: string | null
}[] {
  return handlerArgs('dispatch_intent')
    .map(
      (args) =>
        args.intent as {
          type: string
          data?: {
            chat_id: string
            profile: string
            mode: string
            confirmation: string | null
          }
        },
    )
    .filter((intent) => intent.type === 'ApplyChatProfile')
    .map(
      (intent) =>
        intent.data as {
          chat_id: string
          profile: string
          mode: string
          confirmation: string | null
        },
    )
}

describe('the two apply outcomes, in the selected profile`s kebab', () => {
  it('keeps "Use in this chat" in the kebab of another profile, and not on the used one', async () => {
    draw()
    const usedMenu = await menu('team')
    expect(within(usedMenu).queryByRole('menuitem', { name: apply.useInChat })).toBeNull()
    await fireEvent.keyDown(usedMenu, { key: 'Escape' })

    await open(/^fast/)
    const fastMenu = await menu('fast')
    expect(within(fastMenu).getByRole('menuitem', { name: apply.useInChat })).toBeTruthy()
  })

  it('keeps both applies in the menu of a profile, each with its own scope as a tooltip', async () => {
    draw()
    await open(/^fast/)
    const menuEl = await menu('fast')

    expect(within(menuEl).getByRole('menuitem', { name: apply.useInChat })).toBeTruthy()
    expect(within(menuEl).getByRole('menuitem', { name: copy.useAsDefault })).toBeTruthy()
    const used = within(menuEl).getByRole('menuitem', { name: apply.useInChat })
    const full = within(menuEl).getByRole('menuitem', { name: copy.useAsDefault })
    expect(within(menuEl).getByText(copy.tipUseInChat)).toBeTruthy()
    expect(within(menuEl).getByText(copy.tipMakeDefault)).toBeTruthy()
    expect(used.getAttribute('aria-describedby')).toBeTruthy()
    expect(full.getAttribute('aria-describedby')).toBeTruthy()
  })

  it('sends the selected profile in the session mode, with no token', async () => {
    draw()
    await open(/^fast/)
    const menuEl = await menu('fast')
    await fireEvent.click(within(menuEl).getByRole('menuitem', { name: apply.useInChat }))

    expect(applies()).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
    ])
  })

  it('sends the selected profile in the default mode, which the owner confirms', async () => {
    draw()
    await open(/^fast/)
    const menuEl = await menu('fast')
    await fireEvent.click(within(menuEl).getByRole('menuitem', { name: copy.useAsDefault }))

    expect(applies()).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'default', confirmation: null },
    ])
  })

  it('sends nothing while an apply is in flight', async () => {
    draw({ view: chatProfile({ applying: true }) })
    await open(/^fast/)

    expect(
      (screen.getByRole('button', { name: copy.actionsFor('fast') }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect(applies()).toEqual([])
  })

  it('draws no apply for a chat whose store defines no profile to act on', () => {
    draw({ view: chatProfile({ profiles: [], default_profile: 'gone' }) })

    expect(screen.queryByRole('button', { name: apply.useInChat })).toBeNull()
    expect(screen.queryByRole('button', { name: copy.useAsDefault })).toBeNull()
  })

  it('draws the two outcomes in Spanish too', async () => {
    setLanguage('es')
    const spanish = profileCopy('es')
    draw()

    await open(/^fast/)
    const menuEl = await menu('fast')
    expect(within(menuEl).getByRole('menuitem', { name: spanish.apply.useInChat })).toBeTruthy()
    expect(within(menuEl).getByRole('menuitem', { name: spanish.useAsDefault })).toBeTruthy()
  })
})

// The child's own answer to an apply that RAN, verbatim (profiles-editor T3b, L32):
// `Make default` on a profile whose routing already matched applied, said what it
// did, and the tab drew NOTHING, so the user could not tell anything had happened.
const ANSWER = [
  'el Gentleman applied profile "team" — 0 agents updated.\nNew routing takes effect on the next subagent launch.\nOrchestrator set to anthropic/claude-sonnet-4 in settings.json.',
  'anthropic/claude-sonnet-4 is not in the model catalog; this session keeps its current model.',
]

/**
 * One note as the tab drew it, compared with the child's text UNTOUCHED: the
 * default matcher collapses whitespace, which would hide a lost line break.
 */
function drawnNote(text: string): HTMLElement {
  return screen.getByText(text, { normalizer: (drawn) => drawn })
}

describe("the child's own answer to an apply that ran", () => {
  it('draws every note of it, verbatim, with no word of our own around it', () => {
    draw({ view: chatProfile({ apply_answer: { notes: ANSWER } }) })

    for (const note of ANSWER) {
      const drawn = drawnNote(note)
      expect(drawn.textContent).toBe(note)
    }
  })

  it('keeps the lines the child wrote inside one note', () => {
    draw({ view: chatProfile({ apply_answer: { notes: [ANSWER[0]] } }) })

    expect(drawnNote(ANSWER[0]).textContent?.split('\n')).toHaveLength(3)
  })

  it("draws the child's own words in Spanish too: they are not the app's to translate", () => {
    setLanguage('es')

    draw({ view: chatProfile({ apply_answer: { notes: ANSWER } }) })

    expect(drawnNote(ANSWER[0])).toBeTruthy()
    expect(drawnNote(ANSWER[1])).toBeTruthy()
  })

  it('stops drawing it as soon as a view does not carry it', async () => {
    const drawn = draw({ view: chatProfile({ apply_answer: { notes: ANSWER } }) })
    expect(drawnNote(ANSWER[0])).toBeTruthy()

    await drawn.rerender({ chatId: 'foreground_chat', view: chatProfile(), active: true })

    expect(screen.queryByText(ANSWER[0], { normalizer: (drawn) => drawn })).toBeNull()
  })

  it('draws nothing at all when the answer carries no notes', () => {
    draw({ view: chatProfile({ apply_answer: null }) })

    expect(screen.queryByText(ANSWER[0], { normalizer: (drawn) => drawn })).toBeNull()
  })

  it('draws the answer as one bounded card with a mark and one row per note', () => {
    draw({ view: chatProfile({ apply_answer: { notes: ANSWER } }) })

    const card = document.querySelector('.pvanswers')
    expect(card?.classList.contains('pvbanner')).toBe(true)
    expect(card?.getAttribute('role')).toBe('status')
    expect(card?.querySelector('svg')).not.toBeNull()
    expect(card?.querySelectorAll('.pvanswer')).toHaveLength(ANSWER.length)
  })

  it('styles the card in the notice language instead of bare paragraphs', () => {
    const sheet = PANEL_SOURCE.slice(PANEL_SOURCE.indexOf('<style>'), PANEL_SOURCE.indexOf('</style>'))
    const rule = sheet.match(/\.pvanswers\s*\{([^}]*)\}/)?.[1] ?? ''

    expect(rule).toContain('background: var(--surface2)')
    expect(rule).toContain('border: 1px solid var(--border)')
    expect(rule).toContain('box-shadow: inset 3px 0 0 var(--accent)')
    expect(rule).toContain('overflow-y: auto')
  })
})

/** The component's own `<style>` block text (jsdom lays nothing out). */
function sheetOf(source: string): string {
  return source.slice(source.indexOf('<style>'), source.indexOf('</style>'))
}

/** The body of the rule whose selector is exactly `selector`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  return sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))?.[1] ?? ''
}

describe('the apply answer banner owns an in-flow slot above the profile body', () => {
  it('renders the banner in its own slot before the body instead of over the profile headers', () => {
    draw({ view: chatProfile({ apply_answer: { notes: ANSWER } }) })

    const banner = document.querySelector('.pvanswers') as HTMLElement
    const ready = document.querySelector('.pvready') as HTMLElement
    const body = document.querySelector('.pvmd') as HTMLElement
    const listHead = document.querySelector('.pvheadrow') as HTMLElement
    const editorHead = document.querySelector('.pvehead') as HTMLElement

    expect(banner.parentElement).toBe(ready)
    expect(body.parentElement).toBe(ready)
    expect(banner.compareDocumentPosition(body) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(banner.compareDocumentPosition(listHead) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(banner.compareDocumentPosition(editorHead) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(banner.querySelector('.pvheadrow, .pvehead, .pvefixed')).toBeNull()
  })

  it('keeps the banner non-shrinking and lets the profile body take only the remaining height', () => {
    const panel = sheetOf(PANEL_SOURCE)
    const body = sheetOf(BODY_SOURCE)
    const banner = ruleIn(panel, '.pvready .pvbanner')
    const ready = ruleIn(panel, '.pvready')
    const bodyRule = ruleIn(body, '.pvmd')

    expect(banner).toContain('flex: none')
    expect(banner).not.toMatch(/position:\s*(absolute|fixed)/)
    expect(ready).toContain('display: flex')
    expect(ready).toContain('flex-direction: column')
    expect(ready).toContain('min-height: 0')
    expect(bodyRule).toContain('min-height: 0')
    expect(bodyRule).toContain('flex: 1 1 0')
    expect(bodyRule).not.toContain('height: 100%')
  })
})

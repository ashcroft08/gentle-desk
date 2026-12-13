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
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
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

/** One card's head button, by the name it opens with. */
function head(name: RegExp): HTMLElement {
  return screen.getByRole('button', { name })
}

/** The body a card head controls. */
function body(name: RegExp): HTMLElement {
  const control = head(name)
  return document.getElementById(control.getAttribute('aria-controls') ?? '') as HTMLElement
}

/** Opens a card and answers its body. */
async function open(name: RegExp): Promise<HTMLElement> {
  await fireEvent.click(head(name))
  return body(name)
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

describe('the two apply outcomes, on the profile they act on', () => {
  it('draws "Use in this chat" at the foot of another profile`s card, and not on the used one', async () => {
    draw()

    const fast = await open(/^fast/)
    expect(within(fast).getByRole('button', { name: apply.useInChat })).toBeTruthy()
    // The card this chat already runs offers no apply: it is already used.
    expect(within(body(/^team/)).queryByRole('button', { name: apply.useInChat })).toBeNull()
  })

  it('keeps both applies in the menu of a profile, each with its own scope as a tooltip', async () => {
    draw()

    await fireEvent.click(screen.getByRole('button', { name: copy.actionsFor('fast') }))
    const menu = await screen.findByRole('menu', { name: copy.actionsFor('fast') })

    expect(within(menu).getByRole('menuitem', { name: apply.useInChat })).toBeTruthy()
    expect(within(menu).getByRole('menuitem', { name: copy.useAsDefault })).toBeTruthy()
    // L26: what each one touches is the item's description, never a printed line.
    const used = within(menu).getByRole('menuitem', { name: apply.useInChat })
    const full = within(menu).getByRole('menuitem', { name: copy.useAsDefault })
    expect(within(menu).getByText(copy.tipUseInChat)).toBeTruthy()
    expect(within(menu).getByText(copy.tipMakeDefault)).toBeTruthy()
    expect(used.getAttribute('aria-describedby')).toBeTruthy()
    expect(full.getAttribute('aria-describedby')).toBeTruthy()
  })

  it('sends the card`s profile in the session mode, with no token', async () => {
    draw()

    const fast = await open(/^fast/)
    await fireEvent.click(within(fast).getByRole('button', { name: apply.useInChat }))

    expect(applies()).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
    ])
  })

  it('sends the card`s profile in the default mode, which the owner confirms', async () => {
    draw()

    await fireEvent.click(screen.getByRole('button', { name: copy.actionsFor('fast') }))
    const menu = await screen.findByRole('menu', { name: copy.actionsFor('fast') })
    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.useAsDefault }))

    expect(applies()).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'default', confirmation: null },
    ])
  })

  it('sends nothing while an apply is in flight', async () => {
    draw({ view: chatProfile({ applying: true }) })

    expect((screen.getByRole('button', { name: copy.actionsFor('fast') }) as HTMLButtonElement).disabled).toBe(true)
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

    const fast = await open(/^fast/)
    expect(within(fast).getByRole('button', { name: spanish.apply.useInChat })).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: spanish.actionsFor('fast') }))
    const menu = await screen.findByRole('menu', { name: spanish.actionsFor('fast') })
    expect(within(menu).getByRole('menuitem', { name: spanish.useAsDefault })).toBeTruthy()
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
})

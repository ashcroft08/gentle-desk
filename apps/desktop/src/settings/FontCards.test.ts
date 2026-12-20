// The Appearance section's Typography block (S1, S2, S3, S6): the family picker
// with every option drawn in its own family, the four-step size control whose
// cells carry "Aa" at each step's own pixels, and the live preview - one sentence
// in the current choice beside a path and a command that stay monospace at their
// own size.
//
// The two choices are ONE intent (`SetFont { font, font_size }`, S4): whichever
// control moved, the intent carries BOTH values the live push is drawing, so the
// pair can never be half applied. The block reads that push and never the
// snapshot's copy of it, exactly as the theme cards above do.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { FontSizeView, FontView } from '../contract/bindings'
import { intents, openSettings, pane, pick, snapshotOf } from '../test-support/settings'
import { resetTauriMock, viewState } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import { FONT_SIZES, FONT_SIZE_PX, FONTS, FONT_STACKS } from '../theme/font'
import { APP_CSS } from '../styles/sheet'
import { fontCopy } from './font-copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** What one `SetFont` intent carried. */
type Chosen = { font: FontView; font_size: FontSizeView }

// The testing library only cleans up on its own with vitest globals on.
afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
})

/** The Appearance pane, over the choice the pushed state carries. */
async function appearance(
  font: FontView = 'system',
  size: FontSizeView = '100',
  snapshot?: ReturnType<typeof snapshotOf>,
): Promise<HTMLElement> {
  const dialog = await openSettings({}, '0.1.9', { font, font_size: size }, snapshot)
  await pick(dialog, 'Appearance')
  return pane(dialog)
}

/** jsdom writes a family list back with double quotes: one stack, its quoting. */
function quoted(stack: string): string {
  return stack.replace(/'/g, '"')
}

/** One rule's DECLARATIONS, by its exact selector: comments removed. */
function declarations(css: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = css.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  if (match === null) throw new Error(`no rule for ${selector}`)
  return match[1].replace(/\/\*[\s\S]*?\*\//g, '')
}

/** The `SetFont` intents the bridge received, oldest first. */
function fontIntents(): Chosen[] {
  return intents()
    .map((intent) => intent as { type: string; data?: Chosen })
    .filter((intent) => intent.type === 'SetFont')
    .map((intent) => intent.data!)
}

/** Opens the family picker, the way the user does. */
async function picker(panel: HTMLElement): Promise<void> {
  await fireEvent.click(within(panel).getByRole('button', { name: 'Typography' }))
}

describe('the typography block', () => {
  it('draws the four families, each option in its own family', async () => {
    const panel = await appearance()
    await picker(panel)

    const options = within(panel).getAllByRole('option')
    expect(options).toHaveLength(FONTS.length)
    // One option per family, in the picker's order, named by the dictionary.
    const labels = fontCopy('en').families
    expect(options.map((option) => option.textContent?.replace('Aa', '').trim())).toEqual(
      FONTS.map((font) => labels[font]),
    )
    // ...and each one is DRAWN in that family: the whole point of the list.
    expect(options.map((option) => (option as HTMLElement).style.fontFamily)).toEqual(
      FONTS.map((font) => quoted(FONT_STACKS[font])),
    )
  })

  it('draws four steps, each cell carrying Aa at its own size', async () => {
    const panel = await appearance('system', '100')

    const steps = within(panel).getAllByRole('radio')
    expect(steps.map((step) => step.getAttribute('aria-checked'))).toEqual([
      'false',
      'true',
      'false',
      'false',
    ])

    // The four labels of the artboard, each one a real control.
    for (const step of FONT_SIZES) {
      expect(within(panel).getByRole('radio', { name: fontCopy('en').steps[step] })).toBeTruthy()
    }

    // "Aa" is decoration (the label says the step) drawn at the step's own pixels.
    const drawn = steps.map((step) => step.querySelector('.fnt-step-aa') as HTMLElement)
    expect(drawn.map((aa) => aa.style.fontSize)).toEqual(FONT_SIZES.map((step) => FONT_SIZE_PX[step]))
    expect(drawn.map((aa) => aa.getAttribute('aria-hidden'))).toEqual(['true', 'true', 'true', 'true'])
  })

  it('draws the preview in the current family and size, beside a monospace sample', async () => {
    const panel = await appearance('georgia', '125')

    const sentence = panel.querySelector('.fnt-pv-p') as HTMLElement
    expect(sentence.textContent).toBe(fontCopy('en').previewSentence)
    expect(sentence.style.fontFamily).toBe(quoted(FONT_STACKS.georgia))
    expect(sentence.style.fontSize).toBe('17.5px')

    // The sample keeps the monospace promise by staying out of the choice: no
    // inline family and no inline size, and the stylesheet's own stack and px.
    const sample = panel.querySelector('.fnt-pv-mono') as HTMLElement
    expect(sample.textContent).toContain('cd ~/dev/gentle-desk/crates/runtime/src/app_config')
    expect(sample.style.fontFamily).toBe('')
    expect(sample.style.fontSize).toBe('')
    expect(declarations(APP_CSS, '.fnt-pv-mono')).toMatch(/font-family:\s*ui-monospace/)
    expect(declarations(APP_CSS, '.fnt-pv-mono')).toMatch(/font-size:\s*12\.5px/)
  })

  it('sends both values in one intent, whichever of the two choices moved', async () => {
    const panel = await appearance('system', '100')

    await picker(panel)
    await fireEvent.click(within(panel).getByRole('option', { name: 'Verdana' }))
    expect(fontIntents()).toEqual([{ font: 'verdana', font_size: '100' }])

    // The size moves the family the push is STILL drawing with it, which is what
    // makes the pair one intent and never a half-applied choice.
    await fireEvent.click(within(panel).getByRole('radio', { name: '125 %' }))
    expect(fontIntents()).toEqual([
      { font: 'verdana', font_size: '100' },
      { font: 'system', font_size: '125' },
    ])

    // A choice already chosen is not a change: nothing leaves for it.
    await picker(panel)
    await fireEvent.click(within(panel).getByRole('option', { name: 'System default' }))
    expect(fontIntents()).toHaveLength(2)
  })

  it('draws the choice the live push carries, never the snapshot copy of it', async () => {
    const panel = await appearance(
      'georgia',
      '125',
      snapshotOf(viewState({ font: 'arial', font_size: '90' })),
    )

    expect(within(panel).getByRole('radio', { name: '125 %' }).getAttribute('aria-checked')).toBe(
      'true',
    )
    expect(panel.querySelector('.fnt-pv-p')?.getAttribute('style')).toContain(
      quoted(FONT_STACKS.georgia),
    )

    await picker(panel)
    expect(
      within(panel).getByRole('option', { name: 'Georgia' }).getAttribute('aria-selected'),
    ).toBe('true')
    // The pill names the chosen family, so the control reads without opening it.
    expect(within(panel).getByRole('button', { name: 'Typography' }).textContent).toContain(
      'Georgia',
    )
  })

  it('words the three blocks and the four families in both languages', async () => {
    const panel = await appearance()

    for (const title of ['Typography', 'Size', 'Preview']) {
      expect(within(panel).getByText(title), title).toBeTruthy()
    }
    await picker(panel)
    expect(within(panel).getAllByRole('option')).toHaveLength(FONTS.length)

    setLanguage('es')
    await tick()

    for (const title of ['Tipografía', 'Tamaño', 'Vista previa']) {
      expect(within(panel).getByText(title), title).toBeTruthy()
    }
    // The preview's own sentence follows the language too.
    expect(panel.querySelector('.fnt-pv-p')?.textContent).toBe(fontCopy('es').previewSentence)
    expect(within(panel).getByRole('radio', { name: '110 %' })).toBeTruthy()
  })
})

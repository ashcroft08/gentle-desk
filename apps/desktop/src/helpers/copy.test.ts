// The agent thread's pure rules and its drawn words: every helper status draws a
// chat mark (the approved mapping), the thread's words are iced's own - and since
// 0.2.0 (S3, D4) every word the view owns is written in BOTH languages, with a
// thread drawn from the dictionary changing language in the same tick (S2).
//
// status-panel S11: the agents LIST is gone (its words went with it), and the
// thread's Back control now returns to the CHAT, so its word says so.
//
// The English column is quoted literally: it is what the thread drew before
// 0.2.0, so a change of copy is a change here.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { HelperStatusView } from '../contract/bindings'
import type { MarkKind } from '../icons/shapes'
import { setLanguage } from '../i18n/language.svelte'
import { helperThread } from '../test-support/helper-thread'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import HelperThread from './HelperThread.svelte'
import { DOT, helpersCopy, markOfStatus, threadHeading } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const MARKS: [HelperStatusView, MarkKind][] = [
  ['Running', 'Working'],
  ['Queued', 'Queued'],
  ['Waiting', 'Queued'],
  ['Done', 'NewReply'],
  ['Failed', 'Ended'],
  ['Cancelled', 'Ended'],
]

/** The English dictionary, exactly as the thread drew it before 0.2.0. */
const ENGLISH = {
  threadLabel: 'Agent thread',
  promptLabel: 'What it was asked',
  showMore: 'Show more',
  showLess: 'Show less',
  promptCut: '(cut by the agent)',
  noActivity: 'No activity yet',
  stop: 'Stop',
  stopped: 'Stopped',
  closeThread: 'Close agent thread',
}

/** The Spanish dictionary: neutral Spanish, no voseo and no regionalisms. */
const SPANISH = {
  threadLabel: 'Hilo del agente',
  promptLabel: 'Lo que se le pidió',
  showMore: 'Ver más',
  showLess: 'Ver menos',
  promptCut: '(cortado por el agente)',
  noActivity: 'Todavía no hay actividad',
  stop: 'Detener',
  stopped: 'Detenido',
  closeThread: 'Cerrar hilo del agente',
}

/** The words of one language, as the thread draws them. */
const WORDS = [
  'threadLabel',
  'promptLabel',
  'showMore',
  'showLess',
  'promptCut',
  'noActivity',
  'stop',
  'stopped',
  'closeThread',
] as const

// The testing library only cleans up on its own with vitest globals on.
afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})

describe('markOfStatus', () => {
  it.each(MARKS)('draws %s with the %s chat mark', (status, mark) => {
    expect(markOfStatus(status)).toBe(mark)
  })
})

describe('the thread words', () => {
  const english = helpersCopy('en')
  const spanish = helpersCopy('es')

  it('separates with the middle dot iced uses, never an icon', () => {
    expect(DOT).toBe('\u00b7')
  })

  it('spells the dropped line the way iced does, singular or not', () => {
    expect(english.droppedLine(3)).toBe('3 earlier items were dropped')
    expect(english.droppedLine(1)).toBe('1 earlier items were dropped')
  })

  it('spells the dropped line in Spanish, either number', () => {
    expect(spanish.droppedLine(3)).toBe('Se descartaron 3 elementos anteriores')
    expect(spanish.droppedLine(1)).toBe('Se descartó 1 elemento anterior')
  })

  it('names the helper by its agent and task, or by the task alone', () => {
    expect(threadHeading('explore', 'Inventory of sidebar modules')).toBe(
      'explore - Inventory of sidebar modules',
    )
    expect(threadHeading('', 'Inventory of sidebar modules')).toBe('Inventory of sidebar modules')
    expect(threadHeading('  ', 'Only a task')).toBe('Only a task')
  })

  it('names the stop control for the helper it would stop', () => {
    expect(english.stopNamed('explore - Inventory of sidebar modules')).toBe(
      'Stop explore - Inventory of sidebar modules',
    )
    expect(english.alreadyStopped('explore - Inventory of sidebar modules')).toBe(
      'explore - Inventory of sidebar modules already stopped',
    )
  })

  it('names the stop control in Spanish, for the helper it would stop', () => {
    expect(spanish.stopNamed('explore - Inventory of sidebar modules')).toBe(
      'Detener explore - Inventory of sidebar modules',
    )
    expect(spanish.alreadyStopped('explore - Inventory of sidebar modules')).toBe(
      'explore - Inventory of sidebar modules ya está detenido',
    )
  })
})

describe('the helpers copy', () => {
  it('draws the English words the thread already had', () => {
    const english = helpersCopy('en')
    expect(Object.fromEntries(WORDS.map((word) => [word, english[word]]))).toEqual(ENGLISH)
  })

  it('draws Spanish for the same shape', () => {
    const spanish = helpersCopy('es')
    expect(Object.fromEntries(WORDS.map((word) => [word, spanish[word]]))).toEqual(SPANISH)
  })

  it('translates every word and every line: nothing is left in English', () => {
    const english = helpersCopy('en')
    const spanish = helpersCopy('es')

    for (const word of WORDS) {
      expect(spanish[word], word).not.toBe(english[word])
    }
    // The parametrized entries answer a different sentence in each language.
    expect(spanish.droppedLine(3)).not.toBe(english.droppedLine(3))
    expect(spanish.stopNamed('h')).not.toBe(english.stopNamed('h'))
    expect(spanish.alreadyStopped('h')).not.toBe(english.alreadyStopped('h'))
  })
})

describe('a drawn thread', () => {
  /** The thread's words in `language`, drawn for a helper with no activity. */
  function draw(language: 'en' | 'es'): void {
    setLanguage(language)
    render(HelperThread, {
      props: { thread: helperThread(), onStop: () => {} },
    })
  }

  it('flips its own words in the same tick, with no push and no restart', async () => {
    draw('en')
    expect(screen.getByText('No activity yet')).toBeTruthy()

    // No push and no restart: the thread reads the same reactive language the
    // Settings rail sets.
    setLanguage('es')
    await tick()

    expect(screen.getByText('Todavía no hay actividad')).toBeTruthy()
    setLanguage('en')
  })

  it('labels the box the prompt is read in, in the language of the thread (S12)', async () => {
    setLanguage('en')
    render(HelperThread, { props: { thread: helperThread(), onStop: () => {} } })
    expect(screen.getByText('What it was asked')).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(screen.getByText('Lo que se le pidió')).toBeTruthy()
    setLanguage('en')
  })
})

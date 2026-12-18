// The status panel's own words (status-panel S1-S7): the aside's name, the
// tablist's name, the five tab words, the one line each empty tab draws, the
// labels a task's mark and a job's timestamps carry, and the Revisión tab's
// mode/source words. Written in one language-keyed dictionary beside the panel
// that draws them, exactly as the chat header and the helpers panel do.
import { describe, expect, it } from 'vitest'
import { DOT, panelCopy } from './copy'

/** The English words, exactly as the panel draws them. */
const ENGLISH = {
  label: 'Status panel',
  tabsLabel: 'Panel sections',
  tabs: {
    changes: 'Changes',
    tasks: 'Tasks',
    agents: 'Agents',
    jobs: 'Jobs',
    review: 'Review',
  },
  empty: {
    changes: 'No changes in this worktree',
    tasks: 'No tasks in this chat',
    agents: 'No agents for this chat',
    jobs: 'No jobs',
    review: '\u2014',
  },
  dash: '\u2014',
}

/** Neutral Spanish: no voseo, no regionalisms, accents kept. */
const SPANISH = {
  label: 'Panel de estado',
  tabsLabel: 'Secciones del panel',
  tabs: {
    changes: 'Cambios',
    tasks: 'Tareas',
    agents: 'Agentes',
    jobs: 'Trabajos',
    review: 'Revisión',
  },
  empty: {
    changes: 'Sin cambios en este árbol',
    tasks: 'Sin tareas en este chat',
    agents: 'Este chat no tiene agentes',
    jobs: 'Sin trabajos',
    review: '\u2014',
  },
  dash: '\u2014',
}

/** The plain words of one language: the parameterized lines are functions. */
function words(language: 'en' | 'es'): unknown {
  const copy = panelCopy(language)
  return {
    label: copy.label,
    tabsLabel: copy.tabsLabel,
    tabs: copy.tabs,
    empty: copy.empty,
    dash: copy.dash,
  }
}

describe('the status panel copy', () => {
  it('draws the English words the artboard names', () => {
    expect(words('en')).toEqual(ENGLISH)
  })

  it('draws neutral Spanish for the same shape', () => {
    expect(words('es')).toEqual(SPANISH)
  })

  it('translates every word: nothing is left in English', () => {
    const english = panelCopy('en')
    const spanish = panelCopy('es')

    expect(spanish.label).not.toBe(english.label)
    expect(spanish.tabsLabel).not.toBe(english.tabsLabel)
    expect(Object.keys(spanish.tabs).sort()).toEqual(Object.keys(english.tabs).sort())
    for (const tab of Object.keys(english.tabs) as (keyof typeof english.tabs)[]) {
      expect(spanish.tabs[tab], tab).not.toBe(english.tabs[tab])
    }
    // The dash is a mark, not a word: it is the same in both columns.
    expect(spanish.dash).toBe(english.dash)
    for (const tab of Object.keys(english.empty) as (keyof typeof english.empty)[]) {
      if (tab === 'review') {
        expect(spanish.empty.review, tab).toBe(english.empty.review)
        continue
      }
      expect(spanish.empty[tab], tab).not.toBe(english.empty[tab])
    }
  })

  it('names the mode in effect and the layer that decided it (S7)', () => {
    expect(panelCopy('en').reviewModes).toEqual({
      enabled: 'Enabled',
      disabled: 'Disabled',
      unknown: 'Unknown',
    })
    expect(panelCopy('en').reviewSources).toEqual({
      default: 'default',
      global: 'global',
      clone: 'clone',
      unknown: 'unknown',
    })
    expect(panelCopy('es').reviewModes).toEqual({
      enabled: 'Activada',
      disabled: 'Desactivada',
      unknown: 'Desconocida',
    })
    // "global" is the same layer word in both languages, on purpose.
    expect(panelCopy('es').reviewSources).toEqual({
      default: 'por defecto',
      global: 'global',
      clone: 'del clon',
      unknown: 'desconocida',
    })
  })

  it('writes the task marks in both languages, singular and plural lines included', () => {
    expect(panelCopy('en').todoMarks).toEqual({
      pending: 'Pending',
      'in-progress': 'In progress',
      blocked: 'Blocked',
      done: 'Done',
      dropped: 'Dropped',
      other: 'Unknown',
    })
    expect(panelCopy('es').todoMarks.done).toBe('Hecha')
    expect(panelCopy('es').todoMarks['in-progress']).toBe('En curso')
  })

  it('spells the counted lines and the two job lines', () => {
    expect(panelCopy('en').agentsSummary(1, 1)).toBe(`1 agent ${DOT} 1 running`)
    expect(panelCopy('en').agentsSummary(3, 1)).toBe(`3 agents ${DOT} 1 running`)
    expect(panelCopy('es').agentsSummary(1, 0)).toBe(`1 agente ${DOT} 0 en marcha`)
    expect(panelCopy('es').agentsSummary(3, 1)).toBe(`3 agentes ${DOT} 1 en marcha`)

    expect(panelCopy('en').taskCount(3, 6)).toBe('3 of 6')
    expect(panelCopy('es').taskCount(3, 6)).toBe('3 de 6')

    expect(panelCopy('en').tasksSummary(1, 1, 1)).toBe(
      `1 in progress ${DOT} 1 pending ${DOT} 1 completed`,
    )
    expect(panelCopy('es').tasksSummary(1, 2, 1)).toBe(
      `1 en curso ${DOT} 2 pendientes ${DOT} 1 completada`,
    )
    expect(panelCopy('en').taskGroups).toEqual({
      'in-progress': 'In progress',
      pending: 'Pending',
      done: 'Completed',
      dropped: 'Dropped',
    })
    expect(panelCopy('es').taskGroups.done).toBe('Completadas')
    expect(panelCopy('en').agentGroups).toEqual({ running: 'Running', finished: 'Finished' })
    expect(panelCopy('es').agentGroups).toEqual({ running: 'En marcha', finished: 'Terminados' })

    expect(panelCopy('en').fileCount(1)).toBe('1 file')
    expect(panelCopy('en').fileCount(2)).toBe('2 files')
    expect(panelCopy('es').fileCount(1)).toBe('1 archivo')
    expect(panelCopy('es').fileCount(2)).toBe('2 archivos')

    expect(panelCopy('en').worktrees(['gentle-desk'])).toBe('Worktree: gentle-desk')
    expect(panelCopy('es').worktrees(['a', 'b'])).toBe('Árboles: a, b')

    expect(panelCopy('en').jobLine('exited', '09:30', '1m 00s', 0)).toBe(
      `exited ${DOT} started 09:30 ${DOT} took 1m 00s ${DOT} exit 0`,
    )
    expect(panelCopy('en').jobLine('running', '09:30', null, null)).toBe(
      `running ${DOT} started 09:30`,
    )
    expect(panelCopy('es').jobLine('exited', '09:30', '1m 00s', 0)).toBe(
      `exited ${DOT} empezó 09:30 ${DOT} duró 1m 00s ${DOT} salida 0`,
    )
  })

  it('names each tab with the count it draws, or the word for nothing (S13)', () => {
    const value = { kind: 'value', text: '3' } as const
    const none = { kind: 'none' } as const
    const missing = { kind: 'missing' } as const
    const fraction = { kind: 'fraction', text: '0/3', done: 0, total: 3 } as const

    expect(panelCopy('en').tabName('agents', value)).toBe('Agents 3')
    expect(panelCopy('es').tabName('agents', value)).toBe('Agentes 3')
    // The count a hidden pill no longer draws is still in the NAME.
    expect(panelCopy('en').tabName('jobs', none)).toBe('Jobs, none')
    expect(panelCopy('es').tabName('jobs', none)).toBe('Trabajos, ninguno')
    expect(panelCopy('en').tabName('review', missing)).toBe('Review, no data')
    expect(panelCopy('es').tabName('review', missing)).toBe('Revisión, sin datos')
    // A fraction is said in the app's own words: a reader never hears a slash.
    expect(panelCopy('en').tabName('tasks', fraction)).toBe('Tasks, 0 of 3')
    expect(panelCopy('es').tabName('tasks', fraction)).toBe('Tareas, 0 de 3')
  })

  it('writes the card meta without the status word the mark already says (S12)', () => {
    // The artboard's two cards: «4 turnos · 12 llamadas», and one with no time.
    expect(panelCopy('en').agentMeta(4, 12)).toBe(`4 turns ${DOT} 12 tool calls`)
    expect(panelCopy('es').agentMeta(4, 12)).toBe(`4 turnos ${DOT} 12 llamadas`)
    expect(panelCopy('es').agentMeta(0, 0)).toBe(`0 turnos ${DOT} 0 llamadas`)
  })

  it('spells the two outcomes the desk itself decided, and nothing else (S12)', () => {
    // The card says the TIME alone: the spinner, the check or the cross already
    // says running or ended, so there is no «corre ·»/«terminó ·» to spell.
    expect(panelCopy('es').agentStopped).toBe('Detenido desde la app')
    expect(panelCopy('en').agentStopped).toBe('Stopped from the app')
    expect(panelCopy('es').agentCancelled).toBe('Cancelado')
    expect(panelCopy('en').agentCancelled).toBe('Cancelled')
    expect(panelCopy('es').agentStopped).not.toBe(panelCopy('en').agentStopped)
    expect(panelCopy('es').agentCancelled).not.toBe(panelCopy('en').agentCancelled)
  })

  it('says when the child cut its list or is still counting it', () => {
    expect(panelCopy('en').listNote(true, false)).toBe('The child cut the list')
    expect(panelCopy('en').listNote(false, true)).toBe('The counts are still being read')
    expect(panelCopy('en').listNote(true, true)).toBe(
      `The child cut the list ${DOT} The counts are still being read`,
    )
    expect(panelCopy('es').listNote(true, true)).toBe(
      `El hijo cortó la lista ${DOT} Los recuentos se están leyendo`,
    )
  })
})

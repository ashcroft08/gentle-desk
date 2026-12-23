// How the panel writes its data (status-panel S4-S7): the "N of M" and the bar's
// share, the duration and the clock a job's timestamps become, the letter a
// changed file draws, the glyph a task's mark draws, and the dash a tab shows
// while the child has answered nothing. Plain rules, so they are pinned here and
// the components only draw them.
import { describe, expect, it } from 'vitest'
import {
  CHANGE_LETTERS,
  agentGroups,
  taskCounts,
  taskGroups,
  DASH,
  TODO_GLYPHS,
  clockOf,
  elapsed,
  noteOf,
  pillOf,
  reviewStatus,
  reviewTone,
  shares,
  span,
  tabCount,
  tabPill,
} from './format'
import { helpersPanel, helperRow } from '../test-support/helpers'
import {
  at,
  changesView,
  jobView,
  jobsView,
  panelView,
  reviewView,
  todoView,
} from '../test-support/panel'

describe('the tab counts', () => {
  it('draws the dash while the child has answered for no tab', () => {
    const panel = panelView()

    for (const tab of ['changes', 'tasks', 'agents', 'jobs'] as const) {
      expect(tabCount(tab, panel, null)).toBe(DASH)
    }
  })

  it('counts the changed files the child listed (S5)', () => {
    expect(tabCount('changes', panelView({ changes: changesView({ count: 2 }) }), null)).toBe('2')
  })

  it('draws "N of M" for the tasks (S4)', () => {
    expect(tabCount('tasks', panelView({ todo: todoView({ done: 3, total: 6 }) }), null)).toBe('3/6')
  })

  it('counts the agents the helpers panel carries (S2)', () => {
    const helpers = helpersPanel([helperRow('h1'), helperRow('h2')])

    expect(tabCount('agents', panelView(), helpers)).toBe('2')
  })

  it('counts the jobs the child listed (S6)', () => {
    expect(tabCount('jobs', panelView({ jobs: jobsView([jobView('j1')]) }), null)).toBe('1')
  })
})

describe('the live review status (S1)', () => {
  it('carries the exact label and scope the session reported', () => {
    expect(
      reviewStatus(
        reviewView({
          state: 'in_review',
          label: 'Review in progress',
          scope: 'status-panel.md',
        }),
      ),
    ).toEqual({ label: 'Review in progress', scope: 'status-panel.md' })
  })

  it('keeps just the label when the session reported no scope', () => {
    expect(
      reviewStatus(reviewView({ state: 'draft', label: 'Reviewers running\u2026', scope: null })),
    ).toEqual({ label: 'Reviewers running\u2026', scope: null })
    expect(reviewStatus(reviewView({ state: 'draft', label: 'Reviewers running\u2026', scope: '' }))).toEqual(
      { label: 'Reviewers running\u2026', scope: null },
    )
    // Absent optional scope (an older payload) behaves like no scope.
    expect(reviewStatus(reviewView({ label: '\u2713 Approved' }))).toEqual({
      label: '\u2713 Approved',
      scope: null,
    })
  })

  it('falls back to the state word when a label is absent, and draws nothing with neither', () => {
    expect(reviewStatus(reviewView({ state: 'running', label: null, scope: null }))).toEqual({
      label: 'running',
      scope: null,
    })
    expect(reviewStatus(reviewView({ state: null, label: null, scope: null }))).toBeNull()
    expect(reviewStatus(null)).toBeNull()
  })

  it('tones the live review state like the terminal bar', () => {
    for (const state of ['reviewing', 'in_review', 'checking', 'correction', 'forecast', 'ready']) {
      expect(reviewTone(state), state).toBe('active')
    }
    expect(reviewTone('consent')).toBe('attention')
    for (const state of ['closed', 'approved']) expect(reviewTone(state), state).toBe('done')
    for (const state of ['declined', 'invalidated', 'unavailable', 'unknown', 'other', null, undefined]) {
      expect(reviewTone(state), String(state)).toBe('quiet')
    }
  })
})

describe('the pill a tab draws, and when it draws nothing (S13)', () => {
  it('reads the mark itself: a value, a dash, a zero and a fraction', () => {
    expect(pillOf('8')).toEqual({ kind: 'value', text: '8' })
    expect(pillOf(DASH)).toEqual({ kind: 'missing' })
    // The maintainer's rule: «si no hay nada... no se muestre nada». A zero is
    // nothing to look at, and the dash is not even a zero - it is no answer.
    expect(pillOf('0')).toEqual({ kind: 'none' })
    // «0/3» se queda: it is progress, and the only information the tab has.
    expect(pillOf('0/3')).toEqual({ kind: 'fraction', text: '0/3', done: 0, total: 3 })
    expect(pillOf('12/48')).toEqual({ kind: 'fraction', text: '12/48', done: 12, total: 48 })
    // A fraction of nothing says nothing either.
    expect(pillOf('0/0')).toEqual({ kind: 'none' })
  })

  it('draws no pill while the child has not answered for the section', () => {
    const panel = panelView()

    for (const tab of ['changes', 'tasks', 'agents', 'jobs'] as const) {
      expect(tabPill(tab, panel, null)).toEqual({ kind: 'missing' })
    }
  })

  it('draws the count a section really has', () => {
    expect(tabPill('changes', panelView({ changes: changesView({ count: 8 }) }), null)).toEqual({
      kind: 'value',
      text: '8',
    })
    expect(
      tabPill('tasks', panelView({ todo: todoView({ done: 0, total: 3 }) }), null),
    ).toEqual({ kind: 'fraction', text: '0/3', done: 0, total: 3 })
    expect(tabPill('jobs', panelView({ jobs: jobsView([jobView('j1')]) }), null)).toEqual({
      kind: 'value',
      text: '1',
    })
  })

  it('draws no pill for a zero, whatever the section', () => {
    // Nothing changed, nothing runs, no agent, no task at all: five words alone.
    expect(tabPill('changes', panelView({ changes: changesView({ count: 0 }) }), null)).toEqual({
      kind: 'none',
    })
    expect(tabPill('jobs', panelView({ jobs: jobsView([]) }), null)).toEqual({ kind: 'none' })
    expect(tabPill('agents', panelView(), helpersPanel([]))).toEqual({ kind: 'none' })
    expect(tabPill('tasks', panelView({ todo: todoView({ done: 0, total: 0 }) }), null)).toEqual({
      kind: 'none',
    })
  })
})

describe('the clock of a thing that runs (S10)', () => {
  it('measures a running thing from its own start to now', () => {
    expect(span(1000, null, 29_000)).toEqual({ running: true, ms: 28_000 })
  })

  it('measures a finished thing from its start to its own end, never to now', () => {
    // The end is the child's own: a later `now` does not grow a finished total.
    expect(span(1000, 121_000, 999_999)).toEqual({ running: false, ms: 120_000 })
  })

  it('has no clock for something that has not started', () => {
    // A queued agent has no start time, so nothing is invented for it.
    expect(span(null, null, 29_000)).toBeNull()
    expect(span(null, 121_000, 29_000)).toBeNull()
  })

  it('never answers a negative span when the clocks disagree', () => {
    expect(span(5000, null, 1000)).toEqual({ running: true, ms: 0 })
    expect(span(5000, 1000, 9000)).toEqual({ running: false, ms: 0 })
  })

  it('writes the boundaries the labels draw: seconds, minutes, hours', () => {
    // The seconds rule the panel already uses; the boundaries are pinned here so a
    // ticking label can never widen or narrow them by accident.
    expect(elapsed(0)).toBe('0s')
    expect(elapsed(59_400)).toBe('59s')
    expect(elapsed(60_000)).toBe('1m 00s')
    expect(elapsed(88_000)).toBe('1m 28s')
    expect(elapsed(182_000)).toBe('3m 02s')
    expect(elapsed(3_599_000)).toBe('59m 59s')
    expect(elapsed(3_600_000)).toBe('1h 00m')
    expect(elapsed(3_930_000)).toBe('1h 05m')
  })
})

describe('the task bar', () => {
  it('shares the track by the tasks the child marked done', () => {
    expect(shares(3, 6)).toBe(50)
    expect(shares(0, 6)).toBe(0)
    expect(shares(6, 6)).toBe(100)
  })

  it('draws nothing rather than a division by zero for a list of no tasks', () => {
    expect(shares(0, 0)).toBe(0)
  })
})

describe('the durations and the clocks', () => {
  it('writes a duration in seconds, minutes and hours', () => {
    expect(elapsed(0)).toBe('0s')
    expect(elapsed(58_000)).toBe('58s')
    expect(elapsed(88_400)).toBe('1m 28s')
    expect(elapsed(3_720_000)).toBe('1h 02m')
  })

  it('reads an epoch millisecond as the clock of the reader', () => {
    // The fixture is built from a LOCAL date, so the hour is the same in every
    // time zone the suite runs in.
    expect(clockOf(at(9, 30), 'en')).toBe('09:30')
    expect(clockOf(at(9, 30), 'es')).toBe('09:30')
  })
})

describe('the marks the panel writes', () => {
  it('draws the shell own status letter per changed file (S5)', () => {
    expect(CHANGE_LETTERS).toEqual({
      modified: 'M',
      added: 'A',
      deleted: 'D',
      renamed: 'R',
      untracked: 'U',
      other: '?',
    })
  })

  it('draws a glyph per task mark, and a neutral one for a state it does not know', () => {
    expect(Object.keys(TODO_GLYPHS).sort()).toEqual(
      ['blocked', 'done', 'dropped', 'in-progress', 'other', 'pending'].sort(),
    )
    expect(TODO_GLYPHS.done).not.toBe(TODO_GLYPHS.pending)
    expect(TODO_GLYPHS).toHaveProperty('in-progress')
  })
})

describe('what an agent card says under its counts (S12)', () => {
  it.each([
    ['cancelled: stopped from desktop', 'stopped'],
    ['cancelled: stopped from desktop before start', 'stopped'],
    ['Cancelled: stopped from desktop', 'stopped'],
    ['cancelled', 'cancelled'],
    ['canceled', 'cancelled'],
    ['  Cancelled  ', 'cancelled'],
  ])('reads %s as the desk own outcome', (error, kind) => {
    // gentle-pi writes this phrase itself when the desk sends cancel_subagent
    // (`extensions/gentle-agents.ts` runner.cancel(id, "cancelled: stopped from
    // desktop")), so it is the desk's own doing, never the agent's failure.
    expect(noteOf(error)).toEqual({ kind, text: error })
  })

  it('keeps another failure exactly as the child wrote it', () => {
    const said = 'model quota exceeded: try again in 4m 12s'

    expect(noteOf(said)).toEqual({ kind: 'error', text: said })
  })

  it('has nothing to say about an agent that reported no failure', () => {
    expect(noteOf(null)).toBeNull()
    expect(noteOf('   ')).toBeNull()
  })

describe('the task and agent sections', () => {
  it('groups tasks in the PWA order and keeps the dropped section out of the counts', () => {
    const todo = {
      done: 2,
      total: 5,
      open: 2,
      current: null,
      items: [
        { id: 1, title: 'a', mark: 'done' as const, note: null },
        { id: 2, title: 'b', mark: 'blocked' as const, note: null },
        { id: 3, title: 'c', mark: 'in-progress' as const, note: 'doing' },
        { id: 4, title: 'd', mark: 'dropped' as const, note: null },
      ],
      truncated: false,
    }

    expect(taskGroups(todo).map((group) => group.key)).toEqual([
      'in-progress',
      'pending',
      'done',
      'dropped',
    ])
    expect(taskGroups(todo)[1].items.map((item) => item.title)).toEqual(['b'])
    expect(taskCounts(todo)).toEqual({ inProgress: 1, pending: 1, done: 1 })
  })

  it('groups agents running first, finished second, dropping empty groups', () => {
    const row = (id: string, status: 'Running' | 'Queued' | 'Done' | 'Failed' | 'Cancelled') =>
      helperRow(id, { status })
    const groups = agentGroups([
      row('1', 'Failed'),
      row('2', 'Running'),
      row('3', 'Done'),
      row('4', 'Queued'),
    ])

    expect(groups.map((group) => group.key)).toEqual(['running', 'finished'])
    expect(groups[0].rows.map((entry) => entry.id)).toEqual(['2', '4'])
    expect(groups[1].rows.map((entry) => entry.id)).toEqual(['1', '3'])
    expect(agentGroups([row('1', 'Done')]).map((group) => group.key)).toEqual(['finished'])
  })
})

})

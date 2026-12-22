import { describe, expect, it } from 'vitest'
import { render } from '@testing-library/svelte'
import Icon from './Icon.svelte'
import { ICON_SHAPES, MARK_LABELS, markLabelsCopy, type IconName, type MarkKind } from './shapes'

const NAMES: IconName[] = [
  'plus',
  'search',
  'message-square',
  'folder',
  'folder-open',
  'folder-plus',
  'circle-plus',
  'more',
  'settings',
  'house',
  'info',
  // The Notifications rail entry (notifications T4): Lucide's `bell`.
  'bell',
  // The sidebar toggle (0.9.0): Lucide's `panel-left`, in place of `menu`.
  'panel-left',
  // Its open state: the same window with the side column painted.
  'panel-left-filled',
  // The General rail entry (0.9.0 general S1): Lucide's `activity`, the path the
  // approved artboard `08-general.html` draws first in the rail.
  'activity',
  // The status panel's five sections and the two states of its toggle
  // (status-panel S1-S3).
  'file',
  'list-checks',
  'cog',
  'shield',
  'check',
  'panel-right',
  'panel-right-filled',
  // The chat header's Perfil button (status-panel S11): Lucide's `user`, the head
  // and the shoulders the approved artboard `02-header-icons.html` draws.
  'user',
  // The Settings rail's Celular entry (phone-access T1b, S2): Lucide's
  // `smartphone`, the handset the section is about.
  'smartphone',
  // The sidebar footer's Engram button (engram-view, S1): Lucide's `brain`.
  'brain',
  // The Engram viewer's delete actions: Lucide's `trash-2`.
  'trash',
  // The status popover's review-mode chip (rdd-status S2): the open eye and
  // the crossed-out eye.
  'eye',
  'eyeOff',
]

describe('Icon', () => {
  it('stays out of the accessibility tree', () => {
    const { container } = render(Icon, { props: { name: 'plus' } })
    const svg = container.querySelector('svg')
    expect(svg).not.toBeNull()
    expect(svg?.getAttribute('aria-hidden')).toBe('true')
    expect(svg?.getAttribute('role')).toBeNull()
  })

  it('draws the copied Lucide geometry of every named icon', () => {
    for (const name of NAMES) {
      const { container, unmount } = render(Icon, { props: { name } })
      expect(container.querySelectorAll('path, circle').length).toBeGreaterThan(0)
      unmount()
    }
  })

  // The maintainer's 0.9.0 note: the sidebar toggle reads as a PANEL (the window
  // and the line that marks its side column), not as a menu's three lines. The
  // old `menu` name is gone, so nothing can draw the three lines by accident.
  it('draws the sidebar toggle as a window with its side column', () => {
    const { container } = render(Icon, { props: { name: 'panel-left' } })
    const paths = [...container.querySelectorAll('path')].map((path) => path.getAttribute('d'))
    expect(paths).toEqual([
      'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z',
      'M9 3v18',
    ])
    expect(Object.keys(ICON_SHAPES)).not.toContain('menu')
  })

  it('draws the General rail entry as the artboard\'s activity line', () => {
    // 0.9.0 general S1: the rail's first entry is the house's `activity` glyph,
    // one polyline copied verbatim from the approved artboard.
    const { container } = render(Icon, { props: { name: 'activity' } })
    const paths = [...container.querySelectorAll('path')].map((path) => path.getAttribute('d'))

    expect(paths).toEqual(['M22 12h-4l-3 9L9 3l-3 9H2'])
    expect(container.querySelector('circle')).toBeNull()
    expect(container.querySelector('rect')).toBeNull()
  })

  // The open state of that toggle: the outline and the divider of `panel-left`, plus
  // the side column PAINTED (the filled `rect` kind), so the icon shows what the
  // click will fold.
  it('draws the open sidebar toggle as the same window with its column painted', () => {
    const { container } = render(Icon, { props: { name: 'panel-left-filled' } })
    const paths = [...container.querySelectorAll('path')].map((path) => path.getAttribute('d'))
    expect(paths).toEqual(ICON_SHAPES['panel-left'].map((shape) => (shape.kind === 'path' ? shape.d : '')))
    const painted = container.querySelectorAll('rect[fill="currentColor"]')
    expect(painted).toHaveLength(1)
    expect(painted[0].getAttribute('width')).toBe('6')
    expect(painted[0].getAttribute('x')).toBe('3')
  })

  it('draws the Perfil button as Lucide\'s user: one head and its shoulders', () => {
    // status-panel S11: the profile view is reached by an icon button, so the
    // header needs a person glyph - outline only, like every other button's.
    const { container } = render(Icon, { props: { name: 'user' } })
    const head = container.querySelector('circle')

    expect(head?.getAttribute('cx')).toBe('12')
    expect(head?.getAttribute('cy')).toBe('7')
    expect(head?.getAttribute('r')).toBe('4')
    expect(
      [...container.querySelectorAll('path')].map((path) => path.getAttribute('d')),
    ).toEqual(['M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2'])
    expect(container.querySelector('rect')).toBeNull()
  })

  it('draws the review-mode chip eyes: eye and crossed eye-off (rdd-status S2)', () => {
    const eye = render(Icon, { props: { name: 'eye' } })
    expect([...eye.container.querySelectorAll('path')].map((path) => path.getAttribute('d'))).toEqual([
      'M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0',
    ])
    expect(eye.container.querySelector('circle')?.getAttribute('r')).toBe('3')
    eye.unmount()

    const off = render(Icon, { props: { name: 'eyeOff' } })
    const paths = [...off.container.querySelectorAll('path')].map((path) => path.getAttribute('d'))
    expect(paths).toHaveLength(4)
    expect(paths[3]).toBe('m2 2 20 20')
  })

  it('draws the plus of the design artboard exactly', () => {    const { container } = render(Icon, { props: { name: 'plus' } })
    const paths = [...container.querySelectorAll('path')].map((path) => path.getAttribute('d'))
    expect(paths).toEqual(['M5 12h14', 'M12 5v14'])
  })

  it('draws the Settings gear as one outline around its hub', () => {
    // The gear the footer's gear button draws (settings-dialog S5): Lucide's
    // `settings` icon, the outline plus the one circle, never a filled shape.
    const { container } = render(Icon, { props: { name: 'settings' } })
    const paths = [...container.querySelectorAll('path')].map((path) => path.getAttribute('d'))
    const hub = container.querySelector('circle')

    expect(paths.length).toBe(1)
    expect(paths[0]?.startsWith('M12.22 2h-.44')).toBe(true)
    expect(hub?.getAttribute('cx')).toBe('12')
    expect(hub?.getAttribute('cy')).toBe('12')
    expect(hub?.getAttribute('r')).toBe('3')
    expect(container.querySelector('rect')).toBeNull()
  })

  it('draws the Settings rail icons in the same Lucide style: a house and an info', () => {
    // The rail's Shell home and About and updates entries (settings-dialog L4):
    // Lucide's `house` and `info`, outline-only like the gear above, so the
    // three entries share one stroke and one 24x24 grid.
    const house = render(Icon, { props: { name: 'house' } })
    const housePaths = [...house.container.querySelectorAll('path')].map((path) =>
      path.getAttribute('d'),
    )
    expect(housePaths).toEqual([
      'M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8',
      'M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z',
    ])
    expect(house.container.querySelector('rect')).toBeNull()
    house.unmount()

    const info = render(Icon, { props: { name: 'info' } })
    const ring = info.container.querySelector('circle')
    expect([...info.container.querySelectorAll('path')].map((path) => path.getAttribute('d'))).toEqual(
      ['M12 16v-4', 'M12 8h.01'],
    )
    expect(ring?.getAttribute('r')).toBe('10')
    expect(info.container.querySelector('rect')).toBeNull()
  })
})

describe('the mark names', () => {
  // The six chat states a row marks are this app's own words, so they read in the
  // language the app is set to (0.2.0, S3/D4). `MARK_LABELS` stays the English
  // column, because it is also the default name a bare `Mark` draws.
  const ENGLISH: Record<MarkKind, string> = {
    Working: 'Working',
    Queued: 'Queued',
    Opening: 'Opening',
    NewReply: 'New reply',
    NeedsAttention: 'Needs attention',
    Ended: 'Ended',
  }

  const SPANISH: Record<MarkKind, string> = {
    Working: 'Trabajando',
    Queued: 'En cola',
    Opening: 'Abriendo',
    NewReply: 'Respuesta nueva',
    NeedsAttention: 'Necesita atención',
    Ended: 'Terminado',
  }

  const KINDS: MarkKind[] = [
    'Working',
    'Queued',
    'Opening',
    'NewReply',
    'NeedsAttention',
    'Ended',
  ]

  it('names each state in English exactly as the mark already did', () => {
    expect(markLabelsCopy('en')).toEqual(ENGLISH)
    // The dictionary a bare `Mark` draws its default name from is that column.
    expect(MARK_LABELS).toEqual(ENGLISH)
  })

  it('names each state in Spanish', () => {
    expect(markLabelsCopy('es')).toEqual(SPANISH)
  })

  it('translates every state: no name is left in English', () => {
    const english = markLabelsCopy('en')
    const spanish = markLabelsCopy('es')

    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const kind of KINDS) expect(spanish[kind], kind).not.toBe(english[kind])
  })
})

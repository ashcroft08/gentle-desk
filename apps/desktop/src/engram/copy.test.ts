// The Engram viewer's own words: both language columns, the interpolated lines
// and the localized failure mapping.
import { describe, expect, it } from 'vitest'
import { engramCopy, errorLine } from './copy'

describe('the Engram copy', () => {
  const english = engramCopy('en')
  const spanish = engramCopy('es')

  it('answers the same shape in both languages', () => {
    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    expect(Object.keys(spanish.errors).sort()).toEqual(Object.keys(english.errors).sort())
  })

  it('keeps the product name and translates everything else', () => {
    expect(english.title).toBe('Engram')
    expect(spanish.title).toBe('Engram')
    expect(english.allProjects).toBe('All projects')
    expect(spanish.allProjects).toBe('Todos los proyectos')
    expect(english.searchPlaceholder).not.toBe(spanish.searchPlaceholder)
    expect(english.deleteProject).not.toBe(spanish.deleteProject)
    for (const kind of Object.keys(english.errors) as (keyof typeof english.errors)[]) {
      expect(spanish.errors[kind], kind).not.toBe(english.errors[kind])
      expect(spanish.errors[kind].length, kind).toBeGreaterThan(0)
    }
  })

  it('forms the counts, titles and notices in both languages', () => {
    expect(english.projectOption('shop', 3, 1)).toBe('shop (3 obs, 1 sessions)')
    expect(spanish.projectOption('shop', 3, 1)).toBe('shop (3 obs, 1 sesiones)')
    expect(english.deleteProjectTitle('shop')).toBe('Delete project "shop"?')
    expect(spanish.deleteProjectTitle('shop')).toBe('¿Eliminar el proyecto "shop"?')
    expect(english.deleteProjectLine(101, 954, 774)).toContain('101 observations')
    expect(english.deleteProjectLine(101, 954, 774)).toContain('permanently')
    expect(spanish.deleteProjectLine(101, 954, 774)).toContain('almacén local')
    expect(english.projectDeleted('shop', 2, 1, 3)).toBe(
      'Project "shop" deleted: 2 observations, 1 prompts, 3 sessions.',
    )
    expect(english.deleteObservationTitle('Keep')).toBe('Delete memory "Keep"?')
    expect(spanish.deleteObservationConfirm).toBe('Eliminar memoria permanentemente')
    expect(english.observationDeleted(7)).toBe('Memory #7 deleted.')
    expect(spanish.observationDeleted(7)).toBe('Memoria #7 eliminada.')
    expect(english.revisions(3)).toBe('3 revisions')
    expect(spanish.revisions(3)).toBe('3 revisiones')
  })

  it('names each structured section in both languages', () => {
    for (const kind of ['what', 'why', 'where', 'learned'] as const) {
      expect(english.sectionLabel(kind).length).toBeGreaterThan(0)
      expect(spanish.sectionLabel(kind)).not.toBe(english.sectionLabel(kind))
    }
    expect(english.sectionLabel('what')).toBe('What')
    expect(spanish.sectionLabel('what')).toBe('Qué')
  })

  it('appends the reported detail to the localized failure line only when there is one', () => {
    const unreachable = { kind: 'unreachable' as const, detail: null }
    expect(errorLine(english, unreachable)).toBe(english.errors.unreachable)
    expect(errorLine(spanish, unreachable)).toBe(spanish.errors.unreachable)
    const failed = { kind: 'failed' as const, detail: 'Error: session has observations' }
    expect(errorLine(english, failed)).toBe(
      `${english.errors.failed} (Error: session has observations)`,
    )
    expect(errorLine(english, { kind: 'failed', detail: '   ' })).toBe(english.errors.failed)
  })
})

// The Profile tab's own words (pwa-parity S11, T13c): the read-only labels, the
// apply copy reused from the desktop dictionary, pins and refusals in both
// languages.

import { describe, expect, it } from 'vitest'
import { applyCopy } from '../../../src/profile/apply-copy'
import { controlledCopy } from '../../../src/profile/controlled-copy'
import { profileCopy } from './copy'

describe('the profile tab copy', () => {
  it('has the read-only labels, apply action and edit note in Spanish and English', () => {
    const es = profileCopy('es')
    const en = profileCopy('en')

    expect(es.loading).toBe('Leyendo el perfil de este chat…')
    expect(en.loading).toBe("Reading this chat's profile…")
    expect(es.refresh).toBe('Actualizar perfil')
    expect(en.refresh).toBe('Refresh profile')
    expect(es.empty).toBe('Todavía no se leyó el perfil de este chat.')
    expect(en.empty).toBe("This chat's profile has not been read yet.")
    expect(es.applyAction).toBe('Aplicar en este chat')
    expect(en.applyAction).toBe('Use in this chat')
    expect(es.bound.usingDefault).toBe('Usa el perfil por defecto')
    expect(en.bound.usingDefault).toBe('Uses the default profile')
    expect(es.bound.none).toBe('Sin perfil')
    expect(en.bound.none).toBe('No profile')
    expect(es.editNote).toContain('computadora')
    expect(en.editNote).toContain('computer')
    expect(es.editNote).not.toBe(en.editNote)
  })

  it('reuses the desktop apply and controlled-engineering dictionaries', () => {
    for (const language of ['es', 'en'] as const) {
      const copy = profileCopy(language)
      expect(copy.apply).toEqual(applyCopy(language))
      expect(copy.profiles.controlledLabel).toBe(controlledCopy(language).controlledLabel)
      expect(copy.profiles.controlledOn).toBe(controlledCopy(language).controlledOn)
      expect(copy.profiles.controlledOff).toBe(controlledCopy(language).controlledOff)
    }
    expect(profileCopy('es').apply.notices.busy).not.toBe(
      profileCopy('en').apply.notices.busy,
    )
  })

  it('summarises agents and chains, names pins and maps store reads in both languages', () => {
    const es = profileCopy('es')
    const en = profileCopy('en')

    expect(es.profiles.agents(['orchestrator', 'worker'])).toBe(
      '2 agentes: orchestrator, worker',
    )
    expect(en.profiles.agents(['orchestrator', 'worker'])).toBe(
      '2 agents: orchestrator, worker',
    )
    expect(es.profiles.chains(['*'])).toBe('1 cadena: * de todo el perfil')
    expect(en.profiles.chains(['*'])).toBe('1 chain: * profile-wide')
    expect(es.profiles.chains([])).toBe('Sin cadenas de respaldo.')
    expect(en.profiles.agents([])).toBe('No agents.')
    expect(es.pins.layer('repo')).toBe('Repositorio')
    expect(en.pins.layer('repo')).toBe('Repo')
    expect(es.pins.layer('local')).toBe('Local')
    expect(en.pins.marks).toEqual({ winner: 'wins here', stale: 'stale', invalid: 'invalid' })
    expect(es.pins.marks.winner).toBe('manda aquí')
    expect(es.stores.missing('pins')).toBe('No se pudo leer el almacén de fijados.')
    expect(en.stores.missing('profiles')).toBe('The profiles store could not be read.')
    expect(es.bound.fromSession('session')).toContain('session')
    expect(en.bound.fromSession(null)).toBe("Bound from this chat's session file.")
    expect(es.profiles.modes['full-delegation']).toBe('Delegación completa')
    expect(en.profiles.modes.organic).toBe('Organic')
    expect(es.profiles.agentCount(1)).toBe('1 agente')
    expect(es.profiles.agentCount(2)).toBe('2 agentes')
    expect(en.profiles.agentCount(1)).toBe('1 agent')
    expect(en.profiles.agentCount(2)).toBe('2 agents')
    expect(es.profiles.chainCount(1)).toBe('1 cadena')
    expect(es.profiles.chainCount(2)).toBe('2 cadenas')
    expect(en.profiles.chainCount(1)).toBe('1 chain')
    expect(en.profiles.chainCount(2)).toBe('2 chains')
    expect(es.profiles.details).toBe('Ver detalle')
    expect(en.profiles.details).toBe('Show details')
  })

  it('fills every plain word in both languages with nothing left from the other', () => {
    const es = profileCopy('es')
    const en = profileCopy('en')
    const keys = ['loading', 'refreshing', 'refresh', 'empty', 'applyAction', 'applying', 'editNote', 'unsavedNote', 'chooseProfile', 'chooseMode'] as const
    for (const key of ['details'] as const) {
      expect(es.profiles[key], key).not.toBe(en.profiles[key])
      expect(es.profiles[key].trim(), key).not.toBe('')
      expect(en.profiles[key].trim(), key).not.toBe('')
    }
    for (const key of keys) {
      expect(es[key], key).not.toBe(en[key])
      expect(es[key].trim(), key).not.toBe('')
      expect(en[key].trim(), key).not.toBe('')
    }
    for (const key of ['network', 'refused', 'busy', 'gone', 'unavailable', 'tooMany'] as const) {
      expect(es.failures[key], key).not.toBe(en.failures[key])
    }
  })
})

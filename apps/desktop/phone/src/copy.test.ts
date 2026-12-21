// The phone's notification offer words (web-push T5): both columns exist, say the
// artboard's states and keep the machine's labels in their own language.

import { describe, expect, it } from 'vitest'
import { panelCopy } from '../../src/panel/copy'
import { composerCopy } from './composer/copy'
import { phoneCopy } from './copy'
import { pushCopy } from './push/copy'

describe('the push offer copy', () => {
  it('has the artboard labels in Spanish and English', () => {
    const es = pushCopy('es')
    const en = pushCopy('en')

    expect(es.pushActivate).toBe('Activar avisos')
    expect(es.pushDeactivate).toBe('Desactivar avisos')
    expect(es.pushRetry).toBe('Volver a intentar')
    expect(es.pushBellOn).toBe('Avisos: activos')
    expect(es.pushBellOff).toBe('Avisos: apagados')
    expect(en.pushActivate).toBe('Turn on notifications')
    expect(en.pushDeactivate).toBe('Turn off notifications')
    expect(en.pushRetry).toBe('Try again')
    expect(en.pushBellOn).toBe('Notifications: active')
    expect(en.pushBellOff).toBe('Notifications: off')
    expect(es.pushInstallSteps).toHaveLength(3)
    expect(en.pushInstallSteps).toHaveLength(3)
  })

  it('fills every push word in both languages with nothing left from the other', () => {
    const es = pushCopy('es')
    const en = pushCopy('en')
    const words = [
      'pushInstallTitle',
      'pushInstallBody',
      'pushOfferTitle',
      'pushOfferBody',
      'pushActivate',
      'pushOfferNote',
      'pushActiveTitle',
      'pushActiveBody',
      'pushDeactivate',
      'pushDeniedTitle',
      'pushDeniedBody',
      'pushRetry',
      'pushTooMany',
      'pushUnavailable',
      'pushNetwork',
      'pushRefused',
      'pushBellOn',
      'pushBellOff',
    ] as const

    for (const word of words) {
      expect(es[word], word).not.toBe(en[word])
      expect(es[word].trim(), word).not.toBe('')
      expect(en[word].trim(), word).not.toBe('')
    }
  })
})

describe('the profile tab label (pwa-parity S11, T13c)', () => {
  it('names the sixth tab in both languages', () => {
    expect(phoneCopy('es').profile).toBe('Perfil')
    expect(phoneCopy('en').profile).toBe('Profile')
  })
})

describe('the chat loading screen words (phone-chat-states T3/S6)', () => {
  it('has the artboard status and disabled-composer placeholder in both languages', () => {
    const es = phoneCopy('es')
    const en = phoneCopy('en')

    expect(es.loadingChat).toBe('Cargando conversación...')
    expect(en.loadingChat).toBe('Loading conversation...')
    expect(es.loadingChatPlaceholder).toBe('Escribe un mensaje...')
    expect(en.loadingChatPlaceholder).toBe('Write a message...')
  })

  it('keeps the loaded-chat empty message for a known snapshot with zero rows', () => {
    expect(phoneCopy('es').emptyThread).toBe('Este chat todavía no tiene nada que mostrar')
    expect(phoneCopy('en').emptyThread).toBe('This chat has nothing to show yet')
  })
})

describe('the resume landing words (phone-loading-thumbs T4/S5)', () => {
  it('no longer carries the already-open notice in either language', () => {
    expect('alreadyOpen' in phoneCopy('es')).toBe(false)
    expect('alreadyOpen' in phoneCopy('en')).toBe(false)
  })

  it('keeps the delivered-message line in both languages', () => {
    expect(phoneCopy('es').landedSent).toBe('Se abrió en tu computadora y tu mensaje se envió')
    expect(phoneCopy('en').landedSent).toBe(
      'It opened on your computer and your message was sent',
    )
  })
})

describe('the todo tab copy (phone-todo T1/S1)', () => {
  it('names the todo marks in both languages, matching the desktop panel', () => {
    const es = phoneCopy('es')
    const en = phoneCopy('en')
    expect(es.todoMarks).toEqual(panelCopy('es').todoMarks)
    expect(en.todoMarks).toEqual(panelCopy('en').todoMarks)
    expect(es.todoMarks).toEqual({
      pending: 'Pendiente',
      'in-progress': 'En curso',
      blocked: 'Bloqueada',
      done: 'Hecha',
      dropped: 'Descartada',
      other: 'Desconocida',
    })
    expect(en.todoMarks).toEqual({
      pending: 'Pending',
      'in-progress': 'In progress',
      blocked: 'Blocked',
      done: 'Done',
      dropped: 'Dropped',
      other: 'Unknown',
    })
  })

  it('names the empty list and the truncated note like the desktop panel', () => {
    const es = phoneCopy('es')
    const en = phoneCopy('en')
    expect(es.emptyTasks).toBe('Sin tareas en este chat')
    expect(en.emptyTasks).toBe('No tasks in this chat')
    expect(es.tasksTruncated).toBe(panelCopy('es').listNote(true, false))
    expect(en.tasksTruncated).toBe(panelCopy('en').listNote(true, false))
    expect(es.tasksTruncated).toBe('El hijo cortó la lista')
    expect(en.tasksTruncated).toBe('The child cut the list')
  })

  it('names the section eyebrows and the counts line in both languages', () => {
    const es = phoneCopy('es')
    const en = phoneCopy('en')
    expect(es.tasksSections).toEqual({
      'in-progress': 'En curso',
      pending: 'Pendientes',
      done: 'Completadas',
      dropped: 'Descartadas',
    })
    expect(en.tasksSections).toEqual({
      'in-progress': 'In progress',
      pending: 'Pending',
      done: 'Completed',
      dropped: 'Dropped',
    })
    expect(es.tasksSummary(1, 4, 2)).toBe('1 en curso · 4 pendientes · 2 completadas')
    expect(es.tasksSummary(1, 1, 1)).toBe('1 en curso · 1 pendiente · 1 completada')
    expect(en.tasksSummary(1, 4, 2)).toBe('1 in progress · 4 pending · 2 completed')
    expect('tasksCurrent' in es).toBe(false)
    expect('tasksCurrent' in en).toBe(false)
  })
})

describe('the agent-working refusal copy (phone-resume-dead S2/T1)', () => {
  it('says why the message cannot go right now, in both languages', () => {
    const es = composerCopy('es')
    const en = composerCopy('en')

    expect(es.refusals.working).toBe('El agente está trabajando; probá cuando termine el turno.')
    expect(en.refusals.working).toBe('The agent is working; try again when the turn ends.')
    expect(es.refusals.working).not.toBe(es.refusals.busy)
    expect(en.refusals.working).not.toBe(en.refusals.busy)
  })
})

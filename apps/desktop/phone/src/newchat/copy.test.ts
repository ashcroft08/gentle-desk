// The new-chat sheet words (phone-new-chat S1, T3; artboard states B-F) in both
// languages, including the refused outcomes the screen words itself.

import { describe, expect, it } from 'vitest'
import { composerCopy } from '../composer/copy'
import { newChatCopy } from './copy'

describe('the new-chat copy', () => {
  it('has the artboard labels in Spanish and English', () => {
    const es = newChatCopy('es')
    const en = newChatCopy('en')

    expect(es.title).toBe('Nuevo chat')
    expect(es.folder).toBe('Carpeta')
    expect(es.firstMessage).toBe('Primer mensaje')
    expect(es.start).toBe('Empezar el chat')
    expect(es.retry).toBe('Reintentar')
    expect(es.opening).toBe('Abriendo el chat en la computadora…')
    expect(es.hint).toBe(
      'Se abre un chat nuevo en la computadora, en esa carpeta, con tu mensaje.',
    )
    expect(es.noWorkspaces).toBe('Todavía no hay carpetas. Creá una para empezar un chat.')
    expect(es.understand).toBe('Entendido')
    expect(es.opened).toBe('Chat abierto en la computadora')

    expect(en.title).toBe('New chat')
    expect(en.folder).toBe('Folder')
    expect(en.firstMessage).toBe('First message')
    expect(en.start).toBe('Start the chat')
    expect(en.retry).toBe('Retry')
    expect(en.opening).toBe('Opening the chat on the computer…')
    expect(en.noWorkspaces).toContain('There are no folders yet')
    expect(en.opened).toBe('Chat opened on the computer')
  })

  it('words the live cap, the unknown folder and the existing outcomes', () => {
    const es = newChatCopy('es')
    const en = newChatCopy('en')

    expect(es.refusals.cap).toBe(
      'Ya hay 6 chats abiertos en la computadora. Cerrá uno y volvé a intentar.',
    )
    expect(en.refusals.cap).toBe(
      'There are already 6 chats open on the computer. Close one and try again.',
    )
    expect(es.refusals.noWorkspace).toBe('Esa carpeta ya no existe en la computadora.')
    expect(en.refusals.noWorkspace).toBe('That folder is no longer on the computer.')
    expect(es.refusals.network).toBe(composerCopy('es').refusals.network)
    expect(es.refusals.unavailable).toBe(composerCopy('es').refusals.unavailable)
    expect(en.refusals.network).toBe(composerCopy('en').refusals.network)
    expect(en.refusals.unavailable).toBe(composerCopy('en').refusals.unavailable)
    for (const failure of ['workspaceName', 'workspaceExists', 'workspaceFailed'] as const) {
      expect(es.refusals[failure]).toBe(composerCopy('es').refusals[failure])
      expect(en.refusals[failure]).toBe(composerCopy('en').refusals[failure])
    }
  })

  it('fills every word in both languages with nothing left from the other', () => {
    const es = newChatCopy('es')
    const en = newChatCopy('en')
    const words = [
      'title',
      'folder',
      'firstMessage',
      'placeholder',
      'start',
      'retry',
      'openingLabel',
      'opening',
      'hint',
      'loading',
      'noWorkspaces',
      'understand',
      'opened',
      'newFolder',
      'parentLabel',
      'parentHome',
      'folderName',
      'create',
      'creating',
      'cancel',
      'adoptExisting',
      'adoptTitle',
      'adoptCurrent',
      'adoptUp',
      'adoptUse',
      'adoptUsing',
      'adoptEmpty',
      'adoptTruncated',
      'adoptLoadFailed',
      'adoptList',
    ] as const

    for (const word of words) {
      expect(es[word], word).not.toBe(en[word])
      expect(es[word].trim(), word).not.toBe('')
      expect(en[word].trim(), word).not.toBe('')
    }
  })

  it('words the adopt-existing-folder face in both languages', () => {
    const es = newChatCopy('es')
    const en = newChatCopy('en')

    expect(es.adoptExisting).toBe('Usar una carpeta existente')
    expect(en.adoptExisting).toBe('Use an existing folder')
    expect(es.adoptUse).toBe('Usar esta carpeta')
    expect(en.adoptUse).toBe('Use this folder')
    expect(es.adoptUp).toBe('Subir')
    expect(en.adoptUp).toBe('Up')
    expect(es.adoptEmpty).toBe('No hay subcarpetas aquí')
    expect(en.adoptEmpty).toBe('No subfolders here')
  })
})

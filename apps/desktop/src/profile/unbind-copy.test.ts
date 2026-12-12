// Clearing this chat's session binding, in words (profile-management T5, S7): one
// module per language, read by the head's own action, so a language change redraws
// it in the same tick and nothing is left in English.
//
// What these tests are the authority on: the note says what the OWNER says and no
// more - the launches from now on go back to what the chat started with, a pin can
// still outrank the default, and the profile, the other chats and the running
// orchestrator are untouched - and the failure line says nothing was changed.
import { describe, expect, it } from 'vitest'
import { unbindCopy } from './unbind-copy'

/** The three words of one language, as the component reads them. */
function words(language: 'en' | 'es') {
  const copy = unbindCopy(language)
  return {
    unbind: copy.unbind,
    note: copy.unbindNote('fast'),
    failed: copy.unbindFailed,
  }
}

const ENGLISH = {
  unbind: 'Unbind from this chat',
  note:
    'Subagents this chat launches from now on stop using fast: they go back to the profile ' +
    'this chat started with, or to the shared default (a workspace pin can still outrank it). ' +
    'The profile itself and other chats are unchanged, and the orchestrator already running ' +
    'keeps its routing.',
  failed: 'This chat kept its profile: the binding was not cleared. Nothing was changed.',
}

const SPANISH = {
  unbind: 'Quitar de este chat',
  note:
    'Los subagentes que este chat lance desde ahora dejan de usar fast: vuelven al perfil ' +
    'con el que empezó este chat, o al predeterminado compartido (un perfil fijado del espacio ' +
    'de trabajo todavía puede mandar por encima). El perfil y los demás chats no cambian, y el ' +
    'orquestador que ya está en marcha sigue con su configuración.',
  failed: 'Este chat conserva su perfil: no se pudo quitar la vinculación. No se cambió nada.',
}

describe('the unbind copy', () => {
  it('draws the English words the head draws', () => {
    expect(words('en')).toEqual(ENGLISH)
  })

  it('draws Spanish for the same shape, with nothing left in English', () => {
    expect(words('es')).toEqual(SPANISH)
    for (const line of Object.values(words('es'))) {
      expect(line).not.toMatch(/\b(the|chat profile|subagents|workspace pin)\b/i)
    }
  })

  it('names the profile this chat uses, in both languages', () => {
    expect(unbindCopy('en').unbindNote('team')).toContain('team')
    expect(unbindCopy('es').unbindNote('team')).toContain('team')
    expect(unbindCopy('en').unbindNote('team')).not.toBe(unbindCopy('en').unbindNote('fast'))
  })

  it('says a pin can still outrank the default, which is the launch rule', () => {
    expect(unbindCopy('en').unbindNote('fast')).toMatch(/pin/i)
    expect(unbindCopy('es').unbindNote('fast')).toMatch(/fijado/i)
  })

  it('says the running orchestrator keeps its routing, which the owner guarantees', () => {
    expect(unbindCopy('en').unbindNote('fast')).toMatch(/orchestrator already running/i)
    expect(unbindCopy('es').unbindNote('fast')).toMatch(/orquestador/i)
  })
})

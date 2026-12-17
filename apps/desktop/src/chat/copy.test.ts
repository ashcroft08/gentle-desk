// The chat header's own words (0.2.0, S3 and D5; status-panel S11): the pencil's
// two words, the Perfil button's word and the way back it names once pressed, and
// the status panel's toggle with the running agents' count composed onto it. One
// language-keyed dictionary holds them all; the tablist's name and its three tab
// words went with the tablist (S11). The words a DRAWN header shows are pinned in
// `copy.flip.test.ts`.
//
// The English column is quoted literally - it is what the artboards draw - so a
// change of copy is a change here. The chat's TITLE is not a word of this module:
// it is the session's own name and arrives exactly as stored (D7).
import { describe, expect, it } from 'vitest'
import { chatCopy, panelToggleName } from './copy'

/** The English words, exactly as the header draws them before S11. */
const ENGLISH = {
  // The pencil that renames the chat in place (chat-chrome-helpers S2), and the
  // name its field carries (the row's own field word, reused).
  renameChat: 'Rename chat',
  chatName: 'Chat name',
  // Why the pencil renames nothing while no chat is open.
  renameReason: 'No chat is open to rename.',
  // The Perfil icon button (status-panel S11): what it opens, and what a second
  // press (or Escape) does - back to the chat.
  profileToggle: 'Profile',
  profileBack: 'Back to chat',
  // The Usage icon button (header-usage S1): the view it opens and the way back.
  usageToggle: 'Usage',
  usageBack: 'Back to chat',
  // The status panel's toggle (status-panel S3): one word for the tooltip and
  // the accessible name, and no shortcut in it (S9 ships none).
  panelToggle: 'Status panel',
  // The view modal's own close control (modals-views T1).
  close: 'Close',
}

/** The new-session view's words (welcome-screen T3): the hero's title and the
 *  rose's name. The composer's row names the folder; the hero does not repeat it. */
const ENGLISH_HERO = {
  newSessionTitle: 'New session',
  roseLabel: 'The gentle-shell rose',
}

/** The Spanish hero: neutral Spanish, accents kept, the folder as Rust spells it. */
const SPANISH_HERO = {
  newSessionTitle: 'Nueva sesión',
  roseLabel: 'La rosa de gentle shell',
}

/** The Spanish words: neutral Spanish, no voseo, no regionalisms, accents kept. */
const SPANISH = {
  renameChat: 'Renombrar el chat',
  chatName: 'Nombre del chat',
  renameReason: 'Ningún chat abierto para renombrar.',
  profileToggle: 'Perfil',
  profileBack: 'Volver al chat',
  usageToggle: 'Uso',
  usageBack: 'Volver al chat',
  panelToggle: 'Panel de estado',
  close: 'Cerrar',
}

/** The plain words of one language: the badge's name is a line, not a word. */
function words(language: 'en' | 'es'): unknown {
  const copy = chatCopy(language)
  return {
    renameChat: copy.renameChat,
    chatName: copy.chatName,
    renameReason: copy.renameReason,
    profileToggle: copy.profileToggle,
    profileBack: copy.profileBack,
    usageToggle: copy.usageToggle,
    usageBack: copy.usageBack,
    panelToggle: copy.panelToggle,
    close: copy.close,
  }
}

/** The hero's words of one language: the title and the rose's name alone (the
 *  composer's row already names the folder; the maintainer called it redundant). */
function heroWords(language: 'en' | 'es'): unknown {
  const copy = chatCopy(language)
  return {
    newSessionTitle: copy.newSessionTitle,
    roseLabel: copy.roseLabel,
  }
}

describe('the chat copy', () => {
  it('draws the English words the header already had', () => {
    expect(words('en')).toEqual(ENGLISH)
  })

  it('draws Spanish for the same shape', () => {
    expect(words('es')).toEqual(SPANISH)
  })

  it('translates every word: nothing is left in English', () => {
    const english = words('en') as Record<string, string>
    const spanish = words('es') as Record<string, string>

    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const [word, value] of Object.entries(english)) {
      expect(spanish[word], word).not.toBe(value)
    }
  })

  it('names the working badge in the language of the moment', () => {
    expect(chatCopy('en').workingBadge(1)).toBe('1 agent working')
    expect(chatCopy('en').workingBadge(3)).toBe('3 agents working')
    // One agent is singular, every other count plural, in both languages.
    expect(chatCopy('es').workingBadge(1)).toBe('1 agente trabajando')
    expect(chatCopy('es').workingBadge(3)).toBe('3 agentes trabajando')
  })

  // The count moved off the Agents tab and onto the panel's icon (S11): the
  // button's own name carries it, and it says the panel's word alone at zero.
  it('composes the panel toggle name with the running count', () => {
    expect(panelToggleName(chatCopy('en'), 0)).toBe('Status panel')
    expect(panelToggleName(chatCopy('en'), 1)).toBe('Status panel, 1 agent working')
    expect(panelToggleName(chatCopy('en'), 4)).toBe('Status panel, 4 agents working')
    expect(panelToggleName(chatCopy('es'), 0)).toBe('Panel de estado')
    expect(panelToggleName(chatCopy('es'), 2)).toBe('Panel de estado, 2 agentes trabajando')
  })

  // View B's own words (welcome-screen T3): the centred composer's title and the
  // rose above it. The folder line is the composer row's, not the hero's.
  it('draws the new session’s words, in both languages', () => {
    expect(heroWords('en')).toEqual(ENGLISH_HERO)
    expect(heroWords('es')).toEqual(SPANISH_HERO)
  })

  it('translates the hero too: nothing of it is left in English', () => {
    expect(chatCopy('es').newSessionTitle).not.toBe(chatCopy('en').newSessionTitle)
    expect(chatCopy('es').roseLabel).not.toBe(chatCopy('en').roseLabel)
  })
})

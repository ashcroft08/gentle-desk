// The Phone section's own words (phone-access T1b, S2, S3, S7, S8), from the
// approved artboard `design/phone-access/01-settings.html`: the switch, the three
// states, the two copyable lines, the two actions and the known limits.
//
// This file pins the TWO columns line by line, and the rule every language-keyed
// dictionary here has: the Spanish column is Spanish everywhere - nothing is left
// in the English one - while the two constants that are not words (the guide's
// address and the command that revokes the access) stay exactly as they are in
// both, because an address and a command are named, never translated.
import { describe, expect, it } from 'vitest'
import { GUIDE_URL, REVOKE_COMMAND, phoneCopy } from './phone-copy'

/** The keys of the dictionary whose value is a plain string. */
const WORDS = [
  'switchLabel',
  'offSub',
  'unavailable',
  'unavailableNote',
  'published',
  'howSummary',
  'stepPublish',
  'stepPublishHint',
  'stepOpen',
  'stepOpenHint',
  'copy',
  'rotate',
  'recheck',
  'limits',
  'revoke',
  'rotateWarns',
  'guide',
  'pushTitle',
  'pushHint',
  'pushSwitchLabel',
  'pushOffSub',
  'pushOnSub',
  'pushMomentsLabel',
  'momentNeedsTitle',
  'momentNeedsHint',
  'momentQuestionTitle',
  'momentQuestionHint',
  'momentDoneTitle',
  'momentDoneHint',
  'preconditionsLabel',
  'preconditionAppTitle',
  'preconditionAppHint',
  'preconditionPwaTitle',
  'preconditionPwaHint',
  'pushDevicesLabel',
  'noPushYet',
  'removeDevice',
  'sendTest',
  'pushSecurityLabel',
  'pushSecurityBody',
  'networkTimeout',
  'networkConnect',
  'networkOther',
] as const

/** The two entries that carry a fact the shell sends. */
const FACTS = [
  'listening',
  'startFailed',
  'ready',
  'howBody',
  'subscribedAt',
  'lastPush',
  'lastResultOk',
  'lastResultFailed',
] as const

describe('the phone copy', () => {
  it('words the Spanish column in Spanish', () => {
    const english = phoneCopy('en')
    const spanish = phoneCopy('es')

    for (const word of WORDS) {
      expect(spanish[word], word).not.toBe(english[word])
      expect(spanish[word].trim(), word).not.toBe('')
    }
  })

  it('keeps the machine’s own facts in the sentence it hands back', () => {
    // One function per fact, so no language composes an address on its own.
    for (const language of ['en', 'es'] as const) {
      const words = phoneCopy(language)
      expect(words.ready('mi-pc.mi-red.ts.net')).toContain('mi-pc.mi-red.ts.net')
      expect(words.listening('127.0.0.1:47480')).toContain('127.0.0.1:47480')
      expect(words.startFailed('port taken')).toContain('port taken')
      expect(words.howBody('tailscale serve --bg http://127.0.0.1:47480/abc')).toContain(
        'tailscale serve --bg http://127.0.0.1:47480/abc',
      )
    }
  })

  it('quotes the artboard’s published line and its folded summary', () => {
    // L7's words, verbatim in the two languages the artboard was approved with.
    expect(phoneCopy('es').published).toBe('Publicado en tu red. Ábrelo en el celular:')
    expect(phoneCopy('es').howSummary).toBe('Ver cómo se configuró')
    expect(phoneCopy('es').recheck).toBe('Volver a comprobar')
    expect(phoneCopy('en').published).toBe('Published on your network. Open it on the phone:')
    expect(phoneCopy('en').howSummary).toBe('See how it was set up')
    expect(phoneCopy('en').recheck).toBe('Check again')
  })

  it('names the rotated thing a secret KEY, in both columns and in its one line', () => {
    // The secret no longer appears in the address (the address is the tailnet
    // root, and the secret lives in Tailscale's serve config), so the action is
    // no longer about an address: it is the key that is changed.
    expect(phoneCopy('en').rotate).toBe('Change the secret key')
    expect(phoneCopy('es').rotate).toBe('Cambiar la clave secreta')
    expect(phoneCopy('en').rotateWarns).toBe(
      'Changing the secret key invalidates the previous one: the setup steps come back.',
    )
    expect(phoneCopy('es').rotateWarns).toBe(
      'Cambiar la clave secreta invalida la anterior en el celular: vuelven a aparecer los pasos para publicarla.',
    )
    // Nothing of the two columns calls the secret an address any more.
    for (const language of ['en', 'es'] as const) {
      const words = phoneCopy(language)
      expect(words.rotate.toLowerCase(), language).not.toContain('address')
      expect(words.rotate.toLowerCase(), language).not.toContain('dirección')
      expect(words.rotateWarns.toLowerCase(), language).not.toContain('address')
      expect(words.rotateWarns.toLowerCase(), language).not.toContain('dirección')
    }
  })

  it('points the guide at the page the docs task writes, in one constant', () => {
    expect(GUIDE_URL).toBe('https://github.com/ashcroft08/gentle-desk/blob/main/docs/phone-access.md')
    expect(REVOKE_COMMAND).toBe('tailscale serve --https=443 off')
  })

  it('quotes the notification card labels of the approved artboard', () => {
    expect(phoneCopy('es').pushSwitchLabel).toBe('Avisar al celular')
    expect(phoneCopy('es').pushTitle).toBe('Avisos en el celular')
    expect(phoneCopy('es').removeDevice).toBe('Quitar')
    expect(phoneCopy('es').sendTest).toBe('Mandar un aviso de prueba')
    expect(phoneCopy('en').pushSwitchLabel).toBe('Notify the phone')
    expect(phoneCopy('en').removeDevice).toBe('Remove')
    expect(phoneCopy('en').sendTest).toBe('Send a test notification')
  })

  it('words the last send attempt line in both columns', () => {
    expect(phoneCopy('es').lastResultOk('2m')).toBe('Último aviso: salió hace 2m')
    expect(phoneCopy('es').lastResultFailed('HTTP 403', '2m')).toBe(
      'Último aviso: no salió (HTTP 403) hace 2m',
    )
    expect(phoneCopy('en').lastResultOk('2m')).toBe('Last notification: sent 2m ago')
    expect(phoneCopy('en').lastResultFailed('HTTP 403', '2m')).toBe(
      'Last notification: failed (HTTP 403) 2m ago',
    )
  })

  it('names every fact of the slice once', () => {
    // The four functions are the slice's facts, so a change of shape is a change
    // here: no other entry of either column carries one.
    for (const language of ['en', 'es'] as const) {
      const words = phoneCopy(language)
      for (const fact of FACTS) {
        expect(typeof words[fact], fact).toBe('function')
      }
    }
  })
})

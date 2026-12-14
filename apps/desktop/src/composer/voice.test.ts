// The composer's microphone as plain rules (voice-dictation T2, S1, S3-S5): which
// state each voice slice draws, the one sentence per error code, the honest byte
// counts of an install, the elapsed time of a recording, and the insert that puts
// the transcript at the caret without replacing a word the user typed.
//
// Nothing here reaches the DOM or the child: the component test
// (`Composer.voice.test.ts`) covers the drawing and the commands.
import { describe, expect, it } from 'vitest'
import type { VoiceErrorView, VoiceView_Serialize as VoiceView } from '../contract/bindings'
import { composerCopy } from './copy'
import {
  elapsedLabel,
  formatBytes,
  insertDictation,
  micLabelOf,
  retryOf,
  voiceModeOf,
  voiceProgress,
  windowsPlatform,
} from './voice'

const EN = composerCopy('en')
const ES = composerCopy('es')

/** A voice slice as the child reports it, idle and installed unless a case says otherwise. */
function voice(overrides: Partial<VoiceView> = {}): VoiceView {
  return {
    installed: true,
    installing: false,
    download: null,
    recording: false,
    transcribing: false,
    error: null,
    transcript: null,
    partial: null,
    seq: null,
    ...overrides,
  }
}

describe('the state the mic draws (S4)', () => {
  it('draws an idle mic before anything answered, and asks nothing by itself', () => {
    // A child that never spoke about voice is not a child that said "not
    // installed": the button is what asks, on its first click.
    expect(voiceModeOf(null, false, true)).toBe('idle')
  })

  it('draws the install offer only when the child said it is missing', () => {
    const missing = voice({ installed: false })
    expect(voiceModeOf(missing, false, true)).toBe('idle')
    expect(voiceModeOf(missing, true, true)).toBe('offer')
    // An installed model has nothing to offer, whatever a stale flag says.
    expect(voiceModeOf(voice(), true, true)).toBe('idle')
  })

  it('draws installing, recording and transcribing over everything else', () => {
    expect(voiceModeOf(voice({ installing: true, installed: false }), true, true)).toBe('installing')
    expect(voiceModeOf(voice({ recording: true, error: 'no-speech' }), false, true)).toBe('recording')
    expect(voiceModeOf(voice({ transcribing: true }), false, true)).toBe('transcribing')
  })

  it('names the failure that ended the last dictation', () => {
    expect(voiceModeOf(voice({ error: 'capture-failed' }), false, true)).toBe('error')
    expect(voiceModeOf(voice({ error: 'install-failed' }), true, true)).toBe('error')
  })

  it('hides the whole microphone where dictation cannot run, and names the fix on Windows', () => {
    // S4: an unsupported platform draws no button at all. On Windows the child's
    // `voice_unavailable` is the runtime the native binaries need, and gentle-pi
    // does not check it, so the card says what to install instead of hiding the
    // one thing that explains a failure.
    expect(voiceModeOf(voice({ installed: false, error: 'unavailable' }), false, false)).toBe(
      'hidden',
    )
    expect(voiceModeOf(voice({ installed: false, error: 'unavailable' }), false, true)).toBe('error')
  })

  it('names the button in each state, in the language it is drawn in', () => {
    expect(micLabelOf('idle', EN.voice)).toBe('Dictate (Ctrl+Shift+M)')
    expect(micLabelOf('offer', EN.voice)).toBe('Dictate (Ctrl+Shift+M)')
    expect(micLabelOf('recording', EN.voice)).toBe('Finish dictating')
    expect(micLabelOf('installing', EN.voice)).toBe('Dictate (installing)')
    expect(micLabelOf('transcribing', EN.voice)).toBe('Dictate (transcribing)')
    expect(micLabelOf('error', EN.voice)).toBe('Dictate (Ctrl+Shift+M)')
    expect(micLabelOf('hidden', EN.voice)).toBe('')
    expect(micLabelOf('recording', ES.voice)).toBe('Terminar de dictar')
  })
})

describe('the install (S3)', () => {
  it('reads the bar from the child own bytes, and says nothing when it has none', () => {
    // `download` is present-and-null when no install runs (L5), and a total of 0
    // is a count the child has not learned yet: neither invents a percentage.
    expect(voiceProgress(null)).toEqual({ done: null, total: null, percent: null })
    expect(voiceProgress({ done_bytes: null, total_bytes: null })).toEqual({
      done: null,
      total: null,
      percent: null,
    })
    expect(voiceProgress({ done_bytes: 254_000_000, total_bytes: 670_478_772 })).toEqual({
      done: 254_000_000,
      total: 670_478_772,
      percent: 37,
    })
    expect(voiceProgress({ done_bytes: 10, total_bytes: 0 })).toEqual({
      done: 10,
      total: null,
      percent: null,
    })
  })

  it('never draws a share above what the child reported', () => {
    expect(voiceProgress({ done_bytes: 800, total_bytes: 500 }).percent).toBe(100)
  })

  it('formats the bytes the way the artboard writes them: decimal, rounded', () => {
    expect(formatBytes(670_478_772)).toBe('670 MB')
    expect(formatBytes(254_000_000)).toBe('254 MB')
    expect(formatBytes(1_200_000_000)).toBe('1.2 GB')
    expect(formatBytes(900)).toBe('900 B')
  })

  it('writes the progress line the same way in both languages', () => {
    expect(EN.voice.voiceBytes(formatBytes(254_000_000), formatBytes(670_478_772))).toBe('254 MB of 670 MB')
    expect(ES.voice.voiceBytes(formatBytes(254_000_000), formatBytes(670_478_772))).toBe('254 MB de 670 MB')
    expect(EN.voice.voicePercent(38)).toBe('38%')
    expect(ES.voice.voicePercent(38)).toBe('38 %')
  })
})

describe('the recording (S4)', () => {
  it('counts the elapsed time as minutes and seconds', () => {
    expect(elapsedLabel(0)).toBe('0:00')
    expect(elapsedLabel(7)).toBe('0:07')
    expect(elapsedLabel(61)).toBe('1:01')
    expect(elapsedLabel(-3)).toBe('0:00')
  })
})

describe('the transcript (S5)', () => {
  it('lands where the caret was and keeps every word that was already typed', () => {
    const result = insertDictation('Review the tests', 7, 'and tell me')

    expect(result.text).toBe('Review and tell me the tests')
    // The caret ends after what arrived, so the next typing continues the thought.
    expect(result.caret).toBe('Review and tell me'.length)
  })

  it('appends at the end when there was no caret to keep', () => {
    expect(insertDictation('Review ', null, 'the tests')).toEqual({
      text: 'Review the tests',
      caret: 'Review the tests'.length,
    })
    expect(insertDictation('', null, 'the tests')).toEqual({
      text: 'the tests',
      caret: 'the tests'.length,
    })
  })

  it('puts one space between what was there and what arrived, and never two', () => {
    expect(insertDictation('Hola', null, 'mundo').text).toBe('Hola mundo')
    expect(insertDictation('Hola ', null, 'mundo').text).toBe('Hola mundo')
    expect(insertDictation('Hola', null, ' mundo').text).toBe('Hola mundo')
    // A caret with text after it keeps that text whole.
    expect(insertDictation('uno dos', 3, 'y medio').text).toBe('uno y medio dos')
    expect(insertDictation('', 0, 'todo').text).toBe('todo')
  })

  it('never replaces the draft: the text that was there is still there', () => {
    const draft = 'keep me'
    const result = insertDictation(draft, 4, 'and me')

    expect(result.text.startsWith('keep')).toBe(true)
    expect(result.text).toContain('me')
    expect(draft).toBe('keep me')
  })
})

describe('the one sentence per error code (S4)', () => {
  const codes: VoiceErrorView[] = [
    'install-failed',
    'unavailable',
    'not-installed',
    'already-installed',
    'already-installing',
    'already-recording',
    'not-recording',
    'capture-failed',
    'no-speech',
    'decode-failed',
    'unknown',
  ]

  it('answers a title and a body for every code, in both languages, and never raw text', () => {
    for (const code of codes) {
      for (const copy of [EN, ES]) {
        const sentence = copy.voice.voiceError(code, true)
        expect(sentence.title.length).toBeGreaterThan(0)
        expect(sentence.body.length).toBeGreaterThan(0)
        // The child's raw install and worker text never crosses (L5), so nothing
        // here may read like a code or a path.
        expect(sentence.title).not.toContain(code)
        expect(sentence.body).not.toContain('http')
      }
    }
  })

  it('names the Microsoft runtime fix only where Windows needs it', () => {
    expect(EN.voice.voiceError('unavailable', true).body).toContain('Visual C++ Redistributable')
    expect(ES.voice.voiceError('unavailable', true).body).toContain('Visual C++ Redistributable')
    // Every other code says its own thing on Windows too.
    expect(EN.voice.voiceError('capture-failed', true).body).not.toContain('Visual C++')
  })

  it('retries with the action the failure left open', () => {
    expect(retryOf('install-failed')).toBe('install')
    expect(retryOf('not-installed')).toBe('install')
    // A fix that lives outside the app is checked by asking again.
    expect(retryOf('unavailable')).toBe('status')
    expect(retryOf('already-installing')).toBe('status')
    expect(retryOf('capture-failed')).toBe('start')
    expect(retryOf('no-speech')).toBe('start')
    expect(retryOf('unknown')).toBe('start')
  })
})

describe('the platform', () => {
  it('recognises Windows from the webview own report', () => {
    expect(windowsPlatform('Mozilla/5.0 (Windows NT 10.0; Win64; x64)')).toBe(true)
    expect(windowsPlatform('Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0)')).toBe(false)
    expect(windowsPlatform('')).toBe(false)
  })
})

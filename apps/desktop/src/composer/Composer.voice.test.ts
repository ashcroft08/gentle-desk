// The composer's microphone DRAWN (voice-dictation T2, S1, S3-S5): the artboard's
// sheets A-H, one case per rule - the first click asks the child and starts
// dictating, an install is offered with its size and can be cancelled, the bar
// reads the child's own bytes, the recording counts and can be ended or cancelled,
// the transcript lands at the caret and is never sent, `truncated` is a quiet
// note, every failure is ONE sentence, and an unsupported platform draws no
// microphone at all.
//
// Everything leaves through the generated bindings, so what is asserted is the
// command Rust would receive - and, as important, the commands it must NOT
// receive: nothing here ever sends a prompt.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { VoiceTranscriptView, VoiceView_Serialize as VoiceView } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import Composer from './Composer.svelte'
import { composerCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const EN = composerCopy('en')
const MESSAGE = EN.messageLabel

/** A voice slice as Rust pushes it: installed and idle unless a case says otherwise. */
function voiceView(overrides: Partial<VoiceView> = {}): VoiceView {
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

/** The dictation the child delivers once, in the event its `seq` names. */
function delivered(text: string, truncated = false, seq = 3): VoiceView {
  const transcript: VoiceTranscriptView = { text, truncated }
  return voiceView({ transcript, seq })
}

/** Draws the composer for one chat in one voice state. */
function draw(voice: VoiceView | null = null) {
  const drawn = render(Composer, { props: { chat: 'chat-1', voice } })
  return { ...drawn, box: () => screen.getByRole('textbox', { name: MESSAGE }) as HTMLTextAreaElement }
}

/** The mic, by the name it draws in each state. */
function mic(name = EN.voice.micIdle): HTMLElement {
  return screen.getByRole('button', { name })
}

/** The intents the composer dispatched, oldest first. */
function intents(): unknown[] {
  return handlerArgs('dispatch_intent').map((args) => args.intent)
}

/**
 * The PROMPTS the composer dispatched: what "never sends on its own" is about.
 * A language flip travels through the same command (the tests set it), so the
 * assertion is about `SendPrompt` and nothing else.
 */
function prompts(): unknown[] {
  return intents().filter((intent) => (intent as { type: string }).type === 'SendPrompt')
}

/** Types `value` into the box the way the browser reports it. */
async function type(box: HTMLTextAreaElement, value: string): Promise<void> {
  await fireEvent.input(box, { target: { value } })
}

/** Reports this webview as Windows, which is the one platform whose fix is named. */
function reportWindows(): void {
  Object.defineProperty(window.navigator, 'userAgent', {
    value: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)',
    configurable: true,
  })
}

/** Reports a platform the child can run on, so the mic is drawn (the jsdom default). */
function reportOtherPlatform(): void {
  Object.defineProperty(window.navigator, 'userAgent', {
    value: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0)',
    configurable: true,
  })
}

/** One key press on the window, which is where the composer listens while it records. */
async function key(key: string, options: KeyboardEventInit = {}): Promise<void> {
  window.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, ...options }))
  await tick()
}

afterEach(() => {
  cleanup()
  vi.useRealTimers()
  reportOtherPlatform()
})

beforeEach(() => {
  resetTauriMock()
  reportOtherPlatform()
  setLanguage('en')
  for (const command of [
    'dispatch_intent',
    'attach_images',
    'remove_image',
    'voice_status',
    'voice_install',
    'voice_start',
    'voice_stop',
    'voice_cancel',
    'open_link',
  ]) {
    setHandler(command, () => viewState())
  }
})

describe('the microphone before anything answered (sheet A)', () => {
  it('draws the mic and asks the child nothing until it is used', () => {
    draw(null)

    expect(mic()).toBeTruthy()
    // S2: the status read belongs to the mic, never to a chat open or a mount.
    expect(handlerArgs('voice_status')).toEqual([])
    expect(handlerArgs('voice_start')).toEqual([])
  })

  it('asks for the status on the first click, then starts the dictation it asked for', async () => {
    const { rerender } = draw(null)

    await fireEvent.click(mic())

    expect(handlerArgs('voice_status')).toHaveLength(1)
    expect(handlerArgs('voice_start')).toEqual([])

    // The answer arrives as the next push: the model is installed, so the click
    // that asked goes on to record.
    await rerender({ chat: 'chat-1', voice: voiceView({ recording: true }) })
    expect(handlerArgs('voice_start')).toHaveLength(1)
  })

  it('offers the install on that same click when the model is missing', async () => {
    const { rerender } = draw(null)

    await fireEvent.click(mic())
    await rerender({ chat: 'chat-1', voice: voiceView({ installed: false }) })

    const card = screen.getByRole('dialog', { name: EN.voice.voiceOfferTitle })
    expect(card.textContent).toContain('670 MB')
    expect(handlerArgs('voice_start')).toEqual([])
  })
})

describe('the install (sheet B, sheet C; S3)', () => {
  it('starts the download the person opted into, and nothing before it', async () => {
    const { rerender } = draw(null)

    await fireEvent.click(mic())
    await rerender({ chat: 'chat-1', voice: voiceView({ installed: false }) })
    expect(handlerArgs('voice_install')).toEqual([])

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceOfferAccept }))

    expect(handlerArgs('voice_install')).toHaveLength(1)
    // The card is gone: the child's own progress takes its place.
    expect(screen.queryByRole('dialog', { name: EN.voice.voiceOfferTitle })).toBeNull()
  })

  it('takes "Not now" as the whole answer: no download, and no card', async () => {
    const { rerender } = draw(null)
    await fireEvent.click(mic())
    await rerender({ chat: 'chat-1', voice: voiceView({ installed: false }) })

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceOfferDecline }))

    expect(handlerArgs('voice_install')).toEqual([])
    expect(screen.queryByRole('dialog', { name: EN.voice.voiceOfferTitle })).toBeNull()
    // The mic is still there to ask again.
    expect(mic()).toBeTruthy()
  })

  it('draws the child own bytes and percentage, and can be cancelled', async () => {
    draw(
      voiceView({
        installed: false,
        installing: true,
        download: { done_bytes: 254_000_000, total_bytes: 670_478_772 },
      }),
    )

    const card = screen.getByRole('status', { name: EN.voice.voiceInstallingTitle })
    expect(card.textContent).toContain('254 MB of 670 MB')
    expect(card.textContent).toContain('37%')
    // The mic is drawn but takes nothing while the install runs (sheet C).
    expect(mic(EN.voice.micInstalling).getAttribute('aria-disabled')).toBe('true')

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceCancel }))
    expect(handlerArgs('voice_cancel')).toHaveLength(1)
  })

  it('draws no numbers at all for a total the child has not reported yet', () => {
    draw(voiceView({ installed: false, installing: true, download: { done_bytes: 0, total_bytes: 0 } }))

    const card = screen.getByRole('status', { name: EN.voice.voiceInstallingTitle })
    expect(card.textContent).not.toMatch(/\d+%/)
    expect(card.textContent).not.toContain(' of ')
    // Writing during an install is untouched (sheet C).
    expect(screen.getByRole('textbox', { name: MESSAGE })).toBeTruthy()
  })
})

describe('the recording (sheet D; S4)', () => {
  it('shows the floating pill, counts the time and finishes with the stop button', async () => {
    vi.useFakeTimers()
    draw(voiceView({ recording: true }))

    // The pill says what is happening; the box behind it leaves the accessible tree.
    expect(screen.getByRole('status', { name: 'Recording, 0:00' })).toBeTruthy()
    expect(screen.queryByRole('textbox', { name: MESSAGE })).toBeNull()
    expect(screen.getByText(EN.voice.voiceEscHint)).toBeTruthy()

    await vi.advanceTimersByTimeAsync(7000)
    await tick()
    expect(screen.getByRole('status', { name: 'Recording, 0:07' })).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceStopLabel }))
    expect(handlerArgs('voice_stop')).toHaveLength(1)
  })

  it('keeps the draft visible but inert behind the pill', async () => {
    const { rerender } = draw(voiceView())
    await type(screen.getByRole('textbox', { name: MESSAGE }) as HTMLTextAreaElement, 'keep this')

    await rerender({ chat: 'chat-1', voice: voiceView({ recording: true }) })

    const ghost = document.querySelector('form.composer') as HTMLFormElement | null
    expect(ghost?.hasAttribute('inert')).toBe(true)
    expect(ghost?.getAttribute('aria-hidden')).toBe('true')
    expect((ghost?.querySelector('textarea') as HTMLTextAreaElement | null)?.value).toBe('keep this')
  })

  it('finishes with the stop button, cancels with Escape or the cross and hides the mic', async () => {
    draw(voiceView({ recording: true }))

    expect(screen.queryByRole('button', { name: EN.voice.micStop })).toBeNull()

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceStopLabel }))
    expect(handlerArgs('voice_stop')).toHaveLength(1)

    await key('Escape')
    expect(handlerArgs('voice_cancel')).toHaveLength(1)

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceCancel }))
    expect(handlerArgs('voice_cancel')).toHaveLength(2)
    expect(handlerArgs('voice_stop')).toHaveLength(1)
  })

  it('hides the idle chrome and holds the text back while it records: no Send and Enter sends nothing', async () => {
    draw(voiceView({ recording: true }))

    expect(screen.queryByRole('button', { name: EN.send })).toBeNull()
    expect(screen.queryByRole('button', { name: EN.voice.micIdle })).toBeNull()
    expect(prompts()).toEqual([])
  })
})

describe('the transcription (sheet E; S4)', () => {
  it('says it is working, and takes no microphone again until it ends', () => {
    draw(voiceView({ installed: true, transcribing: true }))

    expect(screen.getByText(EN.voice.voiceTranscribing)).toBeTruthy()
    expect(screen.getByRole('textbox', { name: MESSAGE })).toBeTruthy()
    expect(mic(EN.voice.micTranscribing).getAttribute('aria-disabled')).toBe('true')
    expect(screen.getByRole('button', { name: EN.send }).getAttribute('aria-disabled')).toBe('true')
  })
})

describe('the transcript (sheet F; S1, S5)', () => {
  it('lands where the caret was, keeps the draft and is never sent', async () => {
    const { rerender, box } = draw(voiceView())
    await type(box(), 'Review the tests')
    box().setSelectionRange(7, 7)

    // The click on the mic is what remembers the caret before the box gives way to
    // the strip.
    await fireEvent.click(mic())
    expect(handlerArgs('voice_start')).toHaveLength(1)
    await rerender({ chat: 'chat-1', voice: voiceView({ recording: true }) })

    await rerender({ chat: 'chat-1', voice: delivered('and tell me') })
    // The caret is put back after the flush that writes the draft.
    await tick()

    const drawn = box()
    expect(drawn.value).toBe('Review and tell me the tests')
    expect(drawn.selectionStart).toBe('Review and tell me'.length)
    // S1, S6: the text arrives for review. No prompt is ever dispatched.
    expect(prompts()).toEqual([])
    expect(screen.getByText(EN.voice.voiceInserted)).toBeTruthy()
  })

  it('appends when there was no caret to keep', async () => {
    const { rerender, box } = draw(voiceView())
    await type(box(), 'Review ')

    await rerender({ chat: 'chat-1', voice: delivered('the tests') })

    expect(box().value).toBe('Review the tests')
  })

  it('delivers one event once, however many pushes repeat it', async () => {
    const { rerender, box } = draw(voiceView())
    await type(box(), 'uno')

    const state = delivered('dos', false, 4)
    await rerender({ chat: 'chat-1', voice: state })
    expect(box().value).toBe('uno dos')

    // A status read answers the status and keeps the one-shot it already
    // delivered: the same event, the same `seq`, and nothing inserted twice.
    await rerender({ chat: 'chat-1', voice: { ...state, transcribing: false } })
    expect(box().value).toBe('uno dos')

    // A NEW event is a new dictation, and it inserts again.
    await rerender({ chat: 'chat-1', voice: delivered('tres', false, 5) })
    expect(box().value).toBe('uno dos tres')
  })

  it('says quietly when the child cut the recording', async () => {
    const { rerender, box } = draw(voiceView())
    await type(box(), 'keep')

    await rerender({ chat: 'chat-1', voice: delivered('this and more', true) })

    expect(screen.getByText(EN.voice.voiceTruncated)).toBeTruthy()
    expect(box().value).toBe('keep this and more')
  })
})

describe('the failures (sheet G, sheet H; S4)', () => {
  it('names the microphone in one sentence, and retries by recording again', async () => {
    draw(voiceView({ error: 'capture-failed' }))

    const card = screen.getByRole('alert')
    expect(card.textContent).toContain(EN.voice.voiceError('capture-failed', false).title)
    expect(card.textContent).toContain(EN.voice.voiceError('capture-failed', false).body)

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceRetry }))
    expect(handlerArgs('voice_start')).toHaveLength(1)
  })

  it('names the Windows runtime fix, opens its page and retries by asking again', async () => {
    reportWindows()
    draw(voiceView({ installed: false, error: 'unavailable' }))

    const card = screen.getByRole('alert')
    expect(card.textContent).toContain('Microsoft Visual C++ Redistributable')

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceOpenDownload }))
    expect(handlerArgs('open_link')).toEqual([
      { url: 'https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist' },
    ])

    await fireEvent.click(screen.getByRole('button', { name: EN.voice.voiceRetry }))
    expect(handlerArgs('voice_status')).toHaveLength(1)
  })

  it('hides the whole microphone on a platform dictation cannot run on', () => {
    draw(voiceView({ installed: false, error: 'unavailable' }))

    expect(screen.queryByRole('button', { name: EN.voice.micIdle })).toBeNull()
    expect(screen.queryByRole('alert')).toBeNull()
    // The box itself is untouched: dictation is the only thing missing.
    expect(screen.getByRole('textbox', { name: MESSAGE })).toBeTruthy()
  })
})

describe('the keyboard (sheet A, sheet D)', () => {
  it('toggles the dictation with Ctrl+Shift+M', async () => {
    const { rerender } = draw(voiceView())

    await key('m', { ctrlKey: true, shiftKey: true })
    expect(handlerArgs('voice_start')).toHaveLength(1)

    await rerender({ chat: 'chat-1', voice: voiceView({ recording: true }) })
    await key('m', { ctrlKey: true, shiftKey: true })
    expect(handlerArgs('voice_stop')).toHaveLength(1)
  })

  it('leaves the shortcut alone where there is no microphone to ask', async () => {
    draw(voiceView({ error: 'unavailable' }))

    await key('m', { ctrlKey: true, shiftKey: true })
    expect(handlerArgs('voice_status')).toEqual([])
    expect(handlerArgs('voice_start')).toEqual([])
  })
})

describe('the microphone in both languages', () => {
  it('flips the card, the strip and the failure sentence in the same tick', async () => {
    const { rerender } = draw(voiceView({ installed: false, error: 'capture-failed' }))
    const ES = composerCopy('es')
    expect(screen.getByRole('alert').textContent).toContain(
      EN.voice.voiceError('capture-failed', false).title,
    )

    setLanguage('es')
    await tick()

    expect(screen.getByRole('alert').textContent).toContain(ES.voice.voiceError('capture-failed', false).title)
    expect(screen.getByRole('button', { name: ES.voice.micIdle })).toBeTruthy()

    await rerender({ chat: 'chat-1', voice: voiceView({ recording: true }) })
    expect(screen.getByRole('status', { name: 'Grabando, 0:00' })).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.voice.voiceStopLabel })).toBeTruthy()
    expect(screen.getByText(ES.voice.voiceEscHint)).toBeTruthy()

    setLanguage('en')
    await tick()
    expect(screen.getByRole('button', { name: EN.voice.voiceStopLabel })).toBeTruthy()
  })
})

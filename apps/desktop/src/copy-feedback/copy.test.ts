// The words a copy button says, in both languages, and the one clipboard write
// the page is allowed to make on its own. The words are quoted literally, so a
// change of copy is a change here; the write is pinned as an honest result - a
// landed copy answers true, a refused one and a missing API answer false.
import { describe, expect, it } from 'vitest'
import { installClipboard } from '../test-support/clipboard'
import { COPY_FEEDBACK_MS, copyFeedbackCopy, copyToClipboard } from './copy'

describe('the copy feedback words', () => {
  it('quotes the two words in both languages', () => {
    expect(copyFeedbackCopy('en')).toEqual({ copied: 'Copied', failed: "Couldn't copy" })
    expect(copyFeedbackCopy('es')).toEqual({ copied: 'Copiado', failed: 'No se pudo copiar' })
  })

  it('leaves nothing of the English column in the Spanish one', () => {
    const english = copyFeedbackCopy('en')
    const spanish = copyFeedbackCopy('es')

    expect(Object.keys(spanish).sort()).toEqual(Object.keys(english).sort())
    for (const word of Object.keys(english) as (keyof typeof english)[]) {
      expect(spanish[word], word).not.toBe(english[word])
      expect(spanish[word].trim(), word).not.toBe('')
    }
  })

  it('keeps the word on the button for a second and a half', () => {
    expect(COPY_FEEDBACK_MS).toBe(1500)
  })
})

describe('the page’s own clipboard write', () => {
  it('answers a copy that landed, and writes the exact string it was given', async () => {
    const clipboard = installClipboard()

    expect(await copyToClipboard('tailscale serve --bg http://127.0.0.1:47480/abc')).toBe(true)
    expect(clipboard.written).toEqual(['tailscale serve --bg http://127.0.0.1:47480/abc'])
  })

  it('answers a copy the system refused, having written nothing', async () => {
    const clipboard = installClipboard()
    clipboard.refuse()

    expect(await copyToClipboard('https://mi-pc.mi-red.ts.net/')).toBe(false)
    expect(clipboard.written).toEqual([])
  })

  it('answers a surface with no clipboard at all', async () => {
    installClipboard().remove()

    expect(await copyToClipboard('anything')).toBe(false)
  })
})

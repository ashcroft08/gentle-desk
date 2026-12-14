// The page's own clipboard write, stood in for (the copy-feedback tests): jsdom
// has no `navigator.clipboard`, and the buttons under test are the ones that must
// be honest about the result - so the stub answers like the system does, a
// resolved write for a landed copy and a rejected one for a refused copy.
//
// It never decides anything the components decide: it stands in for a browser API
// only (`test-support/dom-env.ts` records the same rule for its own stubs).

/** What the page put on the clipboard, and the two ways it can fail. */
export interface ClipboardStub {
  /** Every string the page wrote, oldest first. */
  written: string[]
  /** Every later write is refused, like a clipboard another program holds. */
  refuse(): void
  /** The surface has no clipboard API at all (not a secure context). */
  remove(): void
}

/** Puts a working clipboard on `navigator`, answering like the real one. */
export function installClipboard(): ClipboardStub {
  const written: string[] = []
  let refusing = false

  Object.defineProperty(navigator, 'clipboard', {
    value: {
      writeText: (text: string): Promise<void> => {
        if (refusing) return Promise.reject(new Error('the clipboard refused the text'))
        written.push(text)
        return Promise.resolve()
      },
    },
    configurable: true,
  })

  return {
    written,
    refuse(): void {
      refusing = true
    },
    remove(): void {
      Object.defineProperty(navigator, 'clipboard', {
        value: undefined,
        configurable: true,
      })
    },
  }
}

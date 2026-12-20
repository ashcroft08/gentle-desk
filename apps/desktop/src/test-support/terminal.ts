// The clipboard stand-in for terminal tests: jsdom has no `navigator.clipboard`,
// so the copy and paste paths are given a working one that records writes and
// serves a chosen paste text.

export interface TerminalClipboard {
  written: string[]
  setPaste(text: string): void
}

export function installTerminalClipboard(paste = ''): TerminalClipboard {
  const written: string[] = []
  let nextPaste = paste
  Object.defineProperty(navigator, 'clipboard', {
    value: {
      writeText: (text: string): Promise<void> => {
        written.push(text)
        return Promise.resolve()
      },
      readText: (): Promise<string> => Promise.resolve(nextPaste),
    },
    configurable: true,
  })
  return {
    written,
    setPaste(text: string): void {
      nextPaste = text
    },
  }
}

/** Removes the stub so later tests see jsdom's own (absent) clipboard. */
export function removeTerminalClipboard(): void {
  Object.defineProperty(navigator, 'clipboard', {
    value: undefined,
    configurable: true,
  })
}

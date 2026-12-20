// A stand-in for the two xterm modules the terminal panel loads lazily:
// `@xterm/xterm` (the DOM-rendered terminal) and `@xterm/addon-fit`. Tests mock
// them at the module level so the component's real lifecycle stays in the path.
//
// Usage in a test file:
//   vi.mock('@xterm/xterm', () => import('../test-support/xterm-mock').then((m) => m.xtermModule()))
//   vi.mock('@xterm/addon-fit', () => import('../test-support/xterm-mock').then((m) => m.fitModule()))

export type WriteData = string | Uint8Array

/** One fake Terminal instance the component opened. */
export class FakeTerminal {
  options: Record<string, unknown>
  cols = 80
  rows = 24
  writes: WriteData[] = []
  focusCount = 0
  resetCount = 0
  disposed = false
  opened: HTMLElement | null = null
  addons: unknown[] = []
  selection = ''
  dataHandler: ((data: string) => void) | null = null
  keyHandler: ((event: KeyboardEvent) => boolean) | null = null

  constructor(options: Record<string, unknown> = {}) {
    this.options = { ...options }
    terminals.push(this)
  }

  open(element: HTMLElement): void {
    this.opened = element
  }

  loadAddon(addon: unknown): void {
    this.addons.push(addon)
    ;(addon as { activate?: (terminal: FakeTerminal) => void }).activate?.(this)
  }

  write(data: WriteData): void {
    this.writes.push(data)
  }

  focus(): void {
    this.focusCount += 1
  }

  reset(): void {
    this.resetCount += 1
    this.writes = []
  }

  dispose(): void {
    this.disposed = true
  }

  attachCustomKeyEventHandler(handler: (event: KeyboardEvent) => boolean): void {
    this.keyHandler = handler
  }

  getSelection(): string {
    return this.selection
  }

  onData(callback: (data: string) => void): { dispose: () => void } {
    this.dataHandler = callback
    return {
      dispose: () => {
        if (this.dataHandler === callback) this.dataHandler = null
      },
    }
  }

  /** Everything written so far, decoded as UTF-8. */
  text(): string {
    return this.writes
      .map((data) => (typeof data === 'string' ? data : new TextDecoder().decode(data)))
      .join('')
  }
}

/** One fake FitAddon instance; `fit()` reports a deterministic 96x28 grid. */
export class FakeFitAddon {
  fitCount = 0
  terminal: FakeTerminal | null = null

  constructor() {
    fits.push(this)
  }

  activate(terminal: FakeTerminal): void {
    this.terminal = terminal
  }

  fit(): void {
    this.fitCount += 1
    if (this.terminal !== null) {
      this.terminal.cols = 96
      this.terminal.rows = 28
    }
  }

  proposeDimensions(): { cols: number; rows: number } {
    return { cols: 96, rows: 28 }
  }

  dispose(): void {}
}

export const terminals: FakeTerminal[] = []
export const fits: FakeFitAddon[] = []

export function resetXtermMock(): void {
  terminals.length = 0
  fits.length = 0
}

export function xtermModule(): { Terminal: typeof FakeTerminal } {
  return { Terminal: FakeTerminal }
}

export function fitModule(): { FitAddon: typeof FakeFitAddon } {
  return { FitAddon: FakeFitAddon }
}

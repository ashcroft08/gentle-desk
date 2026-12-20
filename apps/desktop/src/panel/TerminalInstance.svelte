<script lang="ts">
  // One tab's real terminal (embedded-terminal T2): xterm core DOM renderer and
  // FitAddon are loaded lazily here, the PTY streams base64 bytes in, keystrokes
  // go back as UTF-8, the theme follows data-theme, and the native WebView menu
  // is replaced by a local copy-or-paste context action.
  import { untrack } from 'svelte'
  import type { FitAddon } from '@xterm/addon-fit'
  import type { Terminal } from '@xterm/xterm'
  import { resizeTerminal, writeTerminal } from '../bridge'
  import type { TerminalPrefsView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { DEFAULT_TERMINAL_PREFS } from '../settings/prefs'
  import { terminalCopy } from './terminal-copy'
  import { copySelection, pasteInto, shortcutAction } from './terminal-input'
  import { readTerminalTheme, TERMINAL_FONT_FAMILY, watchTerminalTheme } from './terminal-theme'
  import type { TerminalState } from './terminal-state.svelte'

  let {
    terminals,
    prefs = DEFAULT_TERMINAL_PREFS,
    sessionId,
    generation,
    active,
  }: {
    terminals: TerminalState
    /** The live Terminal preferences: font, scrollback, cursor and right click. */
    prefs?: TerminalPrefsView
    sessionId: string
    generation: number
    active: boolean
  } = $props()

  const copy = $derived(terminalCopy(language.current))
  let host = $state<HTMLElement | null>(null)
  let ready = $state(false)
  let loadError = $state('')
  let term: Terminal | null = null
  let fit: FitAddon | null = null
  let unsubscribe: (() => void) | null = null
  let stopTheme: (() => void) | null = null
  let observer: ResizeObserver | null = null
  let dataDisposable: { dispose: () => void } | null = null
  let appliedGeneration = 0

  function fitAndResize(focus: boolean): void {
    if (term === null || fit === null || !active) return
    fit.fit()
    if (term.cols > 0 && term.rows > 0) void resizeTerminal(sessionId, term.cols, term.rows)
    if (focus) term.focus()
  }

  function pasteFromClipboard(): void {
    void pasteInto((data) => void writeTerminal(sessionId, data))
  }

  function copyIfAny(): boolean {
    const selection = term?.getSelection() ?? ''
    if (selection === '') return false
    copySelection(selection)
    return true
  }

  /**
   * The right click (settings-improvements T2): what the preference says. `copy`
   * copies only when there is a selection; `paste` always pastes; `smart` - the
   * default a run that chose none keeps - copies a selection and pastes otherwise.
   */
  function localMenu(event: MouseEvent): void {
    event.preventDefault()
    event.stopPropagation()
    term?.focus()
    const behavior = prefs.right_click
    if (behavior === 'copy') {
      copyIfAny()
      return
    }
    if (behavior === 'paste' || !copyIfAny()) pasteFromClipboard()
  }

  function cleanup(): void {
    observer?.disconnect()
    observer = null
    stopTheme?.()
    stopTheme = null
    unsubscribe?.()
    unsubscribe = null
    dataDisposable?.dispose()
    dataDisposable = null
    fit?.dispose()
    fit = null
    term?.dispose()
    term = null
    ready = false
  }

  $effect(() => {
    const element = host
    if (element === null) return
    // The options the terminal STARTS with: read untracked, so a later change to
    // the preference updates the open terminal in place instead of remounting it
    // (and losing its output) - `prefs` is applied by the effect below.
    const initial = untrack(() => prefs)
    let disposed = false
    void Promise.all([
      import('@xterm/xterm'),
      import('@xterm/addon-fit'),
      import('@xterm/xterm/css/xterm.css'),
    ])
      .then(([xterm, addonFit]) => {
        if (disposed) return
        const terminal = new xterm.Terminal({
          fontFamily: TERMINAL_FONT_FAMILY,
          fontSize: initial.font_size,
          cursorBlink: initial.cursor_blink,
          cursorStyle: initial.cursor_style,
          convertEol: false,
          scrollback: initial.scrollback,
          theme: readTerminalTheme(),
        })
        const addon = new addonFit.FitAddon()
        terminal.loadAddon(addon)
        terminal.open(element)
        term = terminal
        fit = addon
        dataDisposable = terminal.onData((data) => {
          void writeTerminal(sessionId, data)
        })
        terminal.attachCustomKeyEventHandler((event) => {
          const action = shortcutAction(event)
          if (action === null) return true
          event.preventDefault()
          if (action === 'copy') copySelection(terminal.getSelection())
          else pasteFromClipboard()
          return false
        })
        stopTheme = watchTerminalTheme((theme) => {
          terminal.options.theme = theme
        })
        unsubscribe = terminals.subscribe(sessionId, (bytes) => terminal.write(bytes))
        if (typeof ResizeObserver === 'function') {
          observer = new ResizeObserver(() => fitAndResize(false))
          observer.observe(element)
        }
        ready = true
        fitAndResize(true)
      })
      .catch((error: unknown) => {
        if (!disposed) loadError = error instanceof Error ? error.message : String(error)
      })
    return () => {
      disposed = true
      cleanup()
    }
  })

  $effect(() => {
    if (!active || !ready) return
    fitAndResize(true)
  })

  // The live preferences (settings-improvements T2): a change applies to the open
  // terminal in place - the cells re-fit so the new font size lands in the PTY's
  // grid - and never to a new instance, so no output is lost.
  $effect(() => {
    const current = prefs
    if (!ready || term === null) return
    term.options.fontSize = current.font_size
    term.options.scrollback = current.scrollback
    term.options.cursorBlink = current.cursor_blink
    term.options.cursorStyle = current.cursor_style
    fitAndResize(false)
  })

  $effect(() => {
    const current = generation
    if (!ready || term === null) return
    if (appliedGeneration !== 0 && appliedGeneration !== current) {
      term.reset()
      fitAndResize(true)
    }
    appliedGeneration = current
  })
</script>

<div class="tp-term-wrap">
  <div class="tp-term" role="group" bind:this={host} oncontextmenu={localMenu}></div>
  {#if !ready && loadError === ''}
    <p class="tp-term-overlay" role="status">{copy.loading}</p>
  {/if}
  {#if loadError !== ''}
    <p class="tp-term-overlay tp-term-error" role="alert">{copy.loadFailed}: {loadError}</p>
  {/if}
</div>

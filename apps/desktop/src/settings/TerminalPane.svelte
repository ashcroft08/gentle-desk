<script lang="ts">
  // The Terminal section (settings-improvements T2): the default shell a new tab
  // starts, the terminal's font size, its scrollback, and the two behaviours -
  // the cursor and the right click. Each control sends the WHOLE preference set,
  // the shape `SetTerminalPrefs` takes, so a change never leaves a field behind.
  //
  // The values are the ones the config holds, handed down by the dialog from the
  // live push: choosing one dispatches the intent and Rust re-emits the clamped
  // slice, so the pane follows what the app HOLDS. "Reset section" asks for the
  // defaults; it changes nothing when the preferences are already the defaults.
  import { dispatchIntent } from '../bridge'
  import type { TerminalPrefsView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import {
    CURSOR_STYLES,
    RIGHT_CLICK,
    SCROLLBACK_PRESETS,
    TERMINAL_FONT_MAX,
    TERMINAL_FONT_MIN,
    TERMINAL_SHELLS,
    clamp,
    inPresets,
  } from './prefs'
  import { terminalPrefsCopy } from './prefs-copy'

  let { prefs }: { prefs: TerminalPrefsView } = $props()

  const copy = $derived(terminalPrefsCopy(language.current))
  const scrollbackOptions = $derived(
    inPresets(prefs.scrollback, SCROLLBACK_PRESETS)
      ? SCROLLBACK_PRESETS
      : [...SCROLLBACK_PRESETS, prefs.scrollback].sort((a, b) => a - b),
  )

  function send(next: Partial<TerminalPrefsView>): void {
    void dispatchIntent({ type: 'SetTerminalPrefs', data: { prefs: { ...prefs, ...next } } })
  }

  function stepFont(delta: number): void {
    const size = clamp(prefs.font_size + delta, TERMINAL_FONT_MIN, TERMINAL_FONT_MAX)
    if (size !== prefs.font_size) send({ font_size: size })
  }

  function chooseScrollback(event: Event): void {
    const value = Number((event.currentTarget as HTMLSelectElement).value)
    if (Number.isFinite(value) && value !== prefs.scrollback) send({ scrollback: value })
  }

  function toggleBlink(): void {
    send({ cursor_blink: !prefs.cursor_blink })
  }
</script>

<div class="prefs">
  <div class="pref">
    <p class="pane-label" id="terminal-shell-label">{copy.shellGroup}</p>
    <div class="seg prefs-seg" role="radiogroup" aria-labelledby="terminal-shell-label" id="settings-control-terminal-shell" tabindex="-1">
      {#each TERMINAL_SHELLS as shell (shell)}
        <button type="button" role="radio" aria-checked={prefs.shell === shell} onclick={() => send({ shell })}>
          {copy.shells[shell]}
        </button>
      {/each}
    </div>
  </div>

  <div class="pref">
    <p class="pane-label" id="terminal-font-label">{copy.fontGroup}</p>
    <div class="prefs-step" role="group" aria-labelledby="terminal-font-label" id="settings-control-terminal-font" tabindex="-1">
      <button type="button" class="btn" aria-label={copy.decrease} disabled={prefs.font_size <= TERMINAL_FONT_MIN} onclick={() => stepFont(-1)}>−</button>
      <span class="prefs-value" aria-live="polite">{prefs.font_size}px</span>
      <button type="button" class="btn" aria-label={copy.increase} disabled={prefs.font_size >= TERMINAL_FONT_MAX} onclick={() => stepFont(1)}>+</button>
    </div>
  </div>

  <div class="pref">
    <label class="pane-label" for="settings-control-terminal-scrollback">{copy.scrollbackGroup}</label>
    <select class="prefs-select" id="settings-control-terminal-scrollback" value={prefs.scrollback} onchange={chooseScrollback}>
      {#each scrollbackOptions as lines (lines)}
        <option value={lines}>{copy.scrollbackOption(lines)}</option>
      {/each}
    </select>
  </div>

  <div class="pref">
    <div class="prefs-row">
      <span class="pane-label" id="terminal-blink-label">{copy.cursorBlink}</span>
      <button
        type="button"
        class="prefs-switch"
        role="switch"
        id="settings-control-terminal-blink"
        aria-checked={prefs.cursor_blink}
        aria-labelledby="terminal-blink-label"
        onclick={toggleBlink}
      ></button>
    </div>
  </div>

  <div class="pref">
    <p class="pane-label" id="terminal-cursor-label">{copy.cursorGroup}</p>
    <div class="seg prefs-seg" role="radiogroup" aria-labelledby="terminal-cursor-label" id="settings-control-terminal-cursor" tabindex="-1">
      {#each CURSOR_STYLES as style (style)}
        <button type="button" role="radio" aria-checked={prefs.cursor_style === style} onclick={() => send({ cursor_style: style })}>
          {copy.cursorStyles[style]}
        </button>
      {/each}
    </div>
  </div>

  <div class="pref">
    <p class="pane-label" id="terminal-rightclick-label">{copy.rightClickGroup}</p>
    <div class="seg prefs-seg" role="radiogroup" aria-labelledby="terminal-rightclick-label" id="settings-control-terminal-rightclick" tabindex="-1">
      {#each RIGHT_CLICK as behavior (behavior)}
        <button type="button" role="radio" aria-checked={prefs.right_click === behavior} onclick={() => send({ right_click: behavior })}>
          {copy.rightClick[behavior]}
        </button>
      {/each}
    </div>
  </div>

  <div class="prefs-foot">
    <button type="button" class="btn" id="settings-control-terminal-reset" onclick={() => void dispatchIntent({ type: 'ResetTerminalPrefs' })}>
      {copy.reset}
    </button>
    <p class="note prefs-note">{copy.resetNote}</p>
  </div>
</div>

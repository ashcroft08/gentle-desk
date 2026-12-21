<script lang="ts">
  import type {
    TerminalCursorStyleView,
    TerminalPrefsView,
    TerminalRightClickView,
    TerminalShellView,
  } from '../../../src/phone/contract'
  import IconButton from '../chrome/IconButton.svelte'
  import Card from './Card.svelte'
  import type { SettingsCopy } from './copy'
  import { CURSOR_STYLES, FONT_PX, RIGHT_CLICK, SCROLLBACK_PRESETS, TERMINAL_SHELLS, withPreset } from './options'

  let {
    prefs,
    copy,
    disabled,
    onChange,
    onReset,
  }: {
    prefs: TerminalPrefsView
    copy: SettingsCopy
    disabled: boolean
    onChange: (prefs: TerminalPrefsView) => void
    onReset: () => void
  } = $props()

  const text = (event: Event): string => (event.currentTarget as HTMLSelectElement).value
  const send = (next: Partial<TerminalPrefsView>): void => onChange({ ...prefs, ...next })
  const scrollbacks = $derived(withPreset(SCROLLBACK_PRESETS, prefs.scrollback))
</script>

<Card title={copy.sections.terminal}>
  <label class="pwa-settings-field">
    <span>{copy.terminal.shell}</span>
    <select class="pwa-settings-select" aria-label={copy.terminal.shell} value={prefs.shell} disabled={disabled}
      onchange={(event) => send({ shell: text(event) as TerminalShellView })}>
      {#each TERMINAL_SHELLS as shell (shell)}
        <option value={shell}>{copy.terminal.shells[shell]}</option>
      {/each}
    </select>
  </label>
  <label class="pwa-settings-field">
    <span>{copy.terminal.font}</span>
    <select class="pwa-settings-select" aria-label={copy.terminal.font} value={prefs.font_size} disabled={disabled}
      onchange={(event) => send({ font_size: Number(text(event)) })}>
      {#each FONT_PX as size (size)}
        <option value={size}>{copy.terminal.fontOption(size)}</option>
      {/each}
    </select>
  </label>
  <label class="pwa-settings-field">
    <span>{copy.terminal.scrollback}</span>
    <select class="pwa-settings-select" aria-label={copy.terminal.scrollback} value={prefs.scrollback} disabled={disabled}
      onchange={(event) => send({ scrollback: Number(text(event)) })}>
      {#each scrollbacks as lines (lines)}
        <option value={lines}>{copy.terminal.scrollbackOption(lines)}</option>
      {/each}
    </select>
  </label>
  <button class="pwa-settings-toggle" type="button" role="switch" aria-checked={prefs.cursor_blink}
    disabled={disabled} onclick={() => send({ cursor_blink: !prefs.cursor_blink })}>
    <span>{copy.terminal.blink}</span>
    <i class="pwa-settings-switch" data-on={prefs.cursor_blink} aria-hidden="true"></i>
  </button>
  <label class="pwa-settings-field">
    <span>{copy.terminal.cursor}</span>
    <select class="pwa-settings-select" aria-label={copy.terminal.cursor} value={prefs.cursor_style} disabled={disabled}
      onchange={(event) => send({ cursor_style: text(event) as TerminalCursorStyleView })}>
      {#each CURSOR_STYLES as style (style)}
        <option value={style}>{copy.terminal.cursorStyles[style]}</option>
      {/each}
    </select>
  </label>
  <label class="pwa-settings-field">
    <span>{copy.terminal.rightClickGroup}</span>
    <select class="pwa-settings-select" aria-label={copy.terminal.rightClickGroup} value={prefs.right_click} disabled={disabled}
      onchange={(event) => send({ right_click: text(event) as TerminalRightClickView })}>
      {#each RIGHT_CLICK as behavior (behavior)}
        <option value={behavior}>{copy.terminal.rightClick[behavior]}</option>
      {/each}
    </select>
  </label>
  <p class="pwa-settings-note">{copy.terminal.note}</p>
  <IconButton icon="restart" label={copy.reset} disabled={disabled} onclick={onReset} />
</Card>

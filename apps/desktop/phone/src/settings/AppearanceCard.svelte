<script lang="ts">
  import type {
    FontSizeView,
    FontView,
    PhoneSettingsView_Serialize as View,
    ThemeView,
  } from '../../../src/phone/contract'
  import Card from './Card.svelte'
  import type { SettingsCopy } from './copy'
  import { FONTS, FONT_SIZES, THEMES } from './options'

  let {
    view,
    copy,
    disabled,
    onTheme,
    onFont,
  }: {
    view: View
    copy: SettingsCopy
    disabled: boolean
    onTheme: (theme: ThemeView) => void
    onFont: (font: FontView, font_size: FontSizeView) => void
  } = $props()

  function pickTheme(event: Event): void {
    onTheme((event.currentTarget as HTMLSelectElement).value as ThemeView)
  }
  function pickFont(event: Event): void {
    onFont((event.currentTarget as HTMLSelectElement).value as FontView, view.font_size)
  }
  function pickSize(event: Event): void {
    onFont(view.font, (event.currentTarget as HTMLSelectElement).value as FontSizeView)
  }
</script>

<Card title={copy.sections.appearance}>
  <label class="pwa-settings-field">
    <span>{copy.appearance.themeLabel}</span>
    <select class="pwa-settings-select" aria-label={copy.appearance.themeLabel} value={view.theme} disabled={disabled} onchange={pickTheme}>
      {#each THEMES as theme (theme)}
        <option value={theme}>{copy.appearance.themes[theme]}</option>
      {/each}
    </select>
  </label>
  <label class="pwa-settings-field">
    <span>{copy.appearance.fontLabel}</span>
    <select class="pwa-settings-select" aria-label={copy.appearance.fontLabel} value={view.font} disabled={disabled} onchange={pickFont}>
      {#each FONTS as font (font)}
        <option value={font}>{copy.appearance.families[font]}</option>
      {/each}
    </select>
  </label>
  <label class="pwa-settings-field">
    <span>{copy.appearance.sizeLabel}</span>
    <select class="pwa-settings-select" aria-label={copy.appearance.sizeLabel} value={view.font_size} disabled={disabled} onchange={pickSize}>
      {#each FONT_SIZES as size (size)}
        <option value={size}>{copy.appearance.sizes[size]}</option>
      {/each}
    </select>
  </label>
</Card>

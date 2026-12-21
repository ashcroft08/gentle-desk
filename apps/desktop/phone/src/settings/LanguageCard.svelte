<script lang="ts">
  import type { LanguageView, PhoneSettingsView_Serialize as View } from '../../../src/phone/contract'
  import Card from './Card.svelte'
  import type { SettingsCopy } from './copy'

  let {
    view,
    copy,
    disabled,
    onLanguage,
  }: {
    view: View
    copy: SettingsCopy
    disabled: boolean
    onLanguage: (language: LanguageView | null) => void
  } = $props()

  function pick(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value
    onLanguage(value === 'auto' ? null : (value as LanguageView))
  }
</script>

<Card title={copy.sections.language}>
  <label class="pwa-settings-field">
    <span>{copy.language.label}</span>
    <select
      class="pwa-settings-select"
      aria-label={copy.language.label}
      value={view.language ?? 'auto'}
      disabled={disabled}
      onchange={pick}
    >
      <option value="auto">{copy.language.auto}</option>
      <option value="en">English</option>
      <option value="es">Español</option>
    </select>
  </label>
  <p class="pwa-settings-note">{copy.language.autoNote}</p>
</Card>

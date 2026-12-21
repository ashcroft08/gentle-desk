<script lang="ts">
  import type { NotificationsMode, PhoneSettingsView_Serialize as View } from '../../../src/phone/contract'
  import Card from './Card.svelte'
  import type { SettingsCopy } from './copy'

  let {
    view,
    copy,
    disabled,
    onNotifications,
  }: {
    view: View
    copy: SettingsCopy
    disabled: boolean
    onNotifications: (mode: NotificationsMode) => void
  } = $props()

  function pick(event: Event): void {
    onNotifications((event.currentTarget as HTMLSelectElement).value as NotificationsMode)
  }
</script>

<Card title={copy.sections.notifications}>
  <label class="pwa-settings-field">
    <span>{copy.notifications.label}</span>
    <select
      class="pwa-settings-select"
      aria-label={copy.notifications.label}
      value={view.notifications}
      disabled={disabled}
      onchange={pick}
    >
      <option value="when-unfocused">{copy.notifications.whenUnfocused}</option>
      <option value="off">{copy.notifications.off}</option>
    </select>
  </label>
</Card>

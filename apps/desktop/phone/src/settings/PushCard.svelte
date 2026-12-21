<script lang="ts">
  import type { LanguageView, PhonePushSettingsView_Serialize as PushView } from '../../../src/phone/contract'
  import IconButton from '../chrome/IconButton.svelte'
  import Card from './Card.svelte'
  import type { SettingsCopy } from './copy'
  import { deviceLines, pushDeviceId } from './device'

  let {
    push,
    copy,
    language,
    disabled,
    onToggle,
    onRemove,
    onTest,
  }: {
    push: PushView
    copy: SettingsCopy
    language: LanguageView
    disabled: boolean
    onToggle: (enabled: boolean) => void
    onRemove: (id: string) => void
    onTest: () => void
  } = $props()
</script>

<Card title={copy.sections.phone}>
  <p class="pwa-settings-note">{copy.phone.note}</p>
  <button class="pwa-settings-toggle" type="button" role="switch" aria-checked={push.enabled}
    disabled={disabled} onclick={() => onToggle(!push.enabled)}>
    <span>{copy.phone.pushLabel}</span>
    <i class="pwa-settings-switch" data-on={push.enabled} aria-hidden="true"></i>
  </button>
  <p class="pwa-settings-note">{push.enabled ? copy.phone.pushOn : copy.phone.pushOff}</p>
  <h3 class="pwa-settings-sub">{copy.phone.devices}</h3>
  {#if push.devices.length === 0}
    <p class="pwa-settings-note">{copy.phone.noDevices}</p>
  {:else}
    <ul class="pwa-settings-list">
      {#each push.devices as device (device.label + '\u0000' + String(device.created_at))}
        {@const id = pushDeviceId(device)}
        <li class="pwa-settings-device">
          <div class="pwa-settings-grow">
            <strong>{device.label}</strong>
            {#each deviceLines(device, copy, language) as line}
              <p class="pwa-settings-note">{line}</p>
            {/each}
          </div>
          <IconButton
            icon="trash"
            label={copy.phone.remove}
            disabled={disabled || id === null}
            onclick={() => { if (id !== null) onRemove(id) }}
          />
        </li>
      {/each}
    </ul>
  {/if}
  <IconButton icon="send" label={copy.phone.test} disabled={disabled} onclick={onTest} />
</Card>

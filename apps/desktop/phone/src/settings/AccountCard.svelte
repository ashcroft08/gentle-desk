<script lang="ts">
  import type { PhoneAccountView_Serialize as AccountRow } from '../../../src/phone/contract'
  import Card from './Card.svelte'
  import type { SettingsCopy } from './copy'

  let { account, copy }: { account: AccountRow[]; copy: SettingsCopy } = $props()
</script>

<Card title={copy.sections.account}>
  <p class="pwa-settings-note">{copy.account.note}</p>
  {#if account.length === 0}
    <p class="pwa-settings-note">{copy.account.noProviders}</p>
  {:else}
    <ul class="pwa-settings-list">
      {#each account as row (row.name)}
        <li class="pwa-settings-account">
          <strong>{row.name}</strong>
          <span class="pwa-settings-tag" data-status={row.status}>{copy.account.statuses[row.status]}</span>
          {#if row.reason !== null && row.reason !== undefined}
            <p class="pwa-settings-note">{row.reason}</p>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</Card>

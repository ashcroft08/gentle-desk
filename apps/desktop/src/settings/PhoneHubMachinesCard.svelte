<script lang="ts">
  // The paired-machines card of Settings › Phone (phone-hub T5c, S1-S3): each
  // row names the machine, its base URL, online state or last seen when
  // offline, and unpairs it by opaque id; the Add machine form stays disabled
  // until all three fields carry text and dispatches the exact payload.
  import { dispatchIntent } from '../bridge'
  import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'
  import { ago } from '../home/ago'
  import { language } from '../i18n/language.svelte'
  import { phoneHubCopy } from './phone-hub-copy'

  let { phone }: { phone: PhoneView } = $props()

  const copy = $derived(phoneHubCopy(language.current))
  const machines = $derived(phone.hub_machines ?? [])
  let name = $state('')
  let baseUrl = $state('')
  let token = $state('')
  const blank = $derived(
    name.trim() === '' || baseUrl.trim() === '' || token.trim() === '',
  )

  /** "Never seen" until the hub has an observed last-seen instant. */
  function lastSeenText(lastSeen: number | null): string {
    if (lastSeen === null) return copy.neverSeen
    return copy.lastSeen(ago(language.current, Date.now(), lastSeen * 1000))
  }

  function add(event: SubmitEvent): void {
    event.preventDefault()
    if (blank) return
    void dispatchIntent({
      type: 'AddHubMachine',
      data: { name: name.trim(), base_url: baseUrl.trim(), token: token.trim() },
    })
  }

  function remove(id: string): void {
    void dispatchIntent({ type: 'RemoveHubMachine', data: { id } })
  }
</script>

<section class="ph-hubmachines" aria-label={copy.hubTitle}>
  <h4 class="ph-hubh">{copy.hubTitle}</h4>
  <p class="ph-hubhint">{copy.hubHint}</p>
  <div class="ph-hubbox">
    {#if machines.length === 0}
      <p class="ph-hubempty">{copy.emptyMachines}</p>
    {:else}
      <ul class="ph-hublist">
        {#each machines as machine (machine.id)}
          <li class="ph-hubrow">
            <div class="ph-hubgrow">
              <b>{machine.name}</b>
              <div class="ph-hubsub">{machine.base_url}</div>
              <div class="ph-hubstate">
                <span class="ph-hubdot" class:ok={machine.online} aria-hidden="true"></span>
                <span>{machine.online ? copy.online : copy.offline}</span>
                {#if !machine.online}
                  <span class="ph-hubsub"> · {lastSeenText(machine.last_seen)}</span>
                {/if}
              </div>
            </div>
            <button class="btn" type="button" onclick={() => remove(machine.id)}>
              {copy.removeMachine}
            </button>
          </li>
        {/each}
      </ul>
    {/if}

    <form class="ph-hubform" onsubmit={add}>
      <p class="ph-hubk">{copy.addTitle}</p>
      <label class="ph-hubfield">
        <span>{copy.nameLabel}</span>
        <input type="text" aria-label={copy.nameLabel} bind:value={name} />
      </label>
      <label class="ph-hubfield">
        <span>{copy.baseUrlLabel}</span>
        <input type="url" aria-label={copy.baseUrlLabel} bind:value={baseUrl} />
      </label>
      <label class="ph-hubfield">
        <span>{copy.tokenLabel}</span>
        <input type="text" aria-label={copy.tokenLabel} bind:value={token} />
      </label>
      <button class="btn accent" type="submit" disabled={blank}>{copy.addMachine}</button>
    </form>
  </div>
</section>

<style>
  .ph-hubmachines { margin-top: 18px; }
  .ph-hubh { margin: 0; font-size: 13px; font-weight: 600; }
  .ph-hubhint { margin: 4px 0 8px; color: var(--muted); font-size: 12px; line-height: 1.5; }
  .ph-hubbox { border-radius: 12px; background: var(--surface2); padding: 14px 16px; }
  .ph-hubempty { margin: 0; color: var(--muted); font-size: 12.5px; }
  .ph-hublist { list-style: none; margin: 0; padding: 0; }
  .ph-hubrow { display: flex; align-items: flex-start; gap: 10px; padding: 8px 0; border-bottom: 1px solid color-mix(in srgb, var(--border) 60%, transparent); }
  .ph-hubrow:last-child { border-bottom: none; }
  .ph-hubgrow { flex: 1; min-width: 0; }
  .ph-hubsub { overflow: hidden; color: var(--faint); font-size: 12px; text-overflow: ellipsis; white-space: nowrap; }
  .ph-hubstate { display: flex; align-items: center; gap: 6px; margin-top: 4px; color: var(--muted); font-size: 12px; }
  .ph-hubdot { width: 8px; height: 8px; border-radius: 50%; background: var(--faint); }
  .ph-hubdot.ok { background: var(--success); }
  .ph-hubform { display: grid; gap: 8px; margin-top: 12px; padding-top: 10px; border-top: 1px dashed var(--border); }
  .ph-hubk { margin: 0; color: var(--muted); font-size: 12px; font-weight: 600; }
  .ph-hubfield { display: grid; gap: 3px; color: var(--faint); font-size: 11.5px; }
  .ph-hubfield input { padding: 6px 8px; border: 1px solid var(--border); border-radius: 8px; background: var(--surface); color: var(--text); font-size: 12.5px; }
</style>

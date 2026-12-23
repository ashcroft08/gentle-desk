<script lang="ts">
  // The agent card of Settings › Phone (phone-hub T5c, S1-S3): generate the
  // machine-to-machine pairing token once, show it in a monospace block with a
  // Clear action, and name the exact /hub/v1 serve line only when the phone
  // settings already carry a real port from the server's own command.
  import { dispatchIntent } from '../bridge'
  import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { phoneHubCopy } from './phone-hub-copy'

  let { phone }: { phone: PhoneView } = $props()

  const copy = $derived(phoneHubCopy(language.current))
  const token = $derived(
    typeof phone.hub_agent_token === 'string' && phone.hub_agent_token !== ''
      ? phone.hub_agent_token
      : null,
  )
  const serveLine = $derived(hubServeLine(phone.command))

  /** The exact agent serve line, reusing the port the phone serve line holds. */
  function hubServeLine(command: string | null): string | null {
    if (command === null) return null
    const match = /127\.0\.0\.1:(\d+)/.exec(command)
    if (match === null) return null
    return `tailscale serve --bg --set-path /hub/v1 http://127.0.0.1:${match[1]}/hub/v1`
  }

  function generate(): void {
    void dispatchIntent({ type: 'GenerateHubAgentToken' })
  }

  function clear(): void {
    void dispatchIntent({ type: 'ClearHubAgentToken' })
  }
</script>

<section class="ph-hubcard" aria-label={copy.agentTitle}>
  <h4 class="ph-hubh">{copy.agentTitle}</h4>
  <p class="ph-hubhint">{copy.agentHint}</p>
  <code class="ph-hubserve">{serveLine ?? '/hub/v1'}</code>
  <div class="ph-hubbox">
    {#if token === null}
      <button class="btn accent" type="button" onclick={generate}>{copy.generateToken}</button>
    {:else}
      <code class="ph-hubtoken">{token}</code>
      <p class="ph-hubhint">{copy.tokenHint}</p>
      <div class="ph-hubacts">
        <button class="btn" type="button" onclick={clear}>{copy.clearToken}</button>
      </div>
    {/if}
  </div>
</section>

<style>
  .ph-hubcard { margin-top: 18px; }
  .ph-hubh { margin: 0; font-size: 13px; font-weight: 600; }
  .ph-hubhint { margin: 4px 0 8px; color: var(--muted); font-size: 12px; line-height: 1.5; }
  .ph-hubserve { display: block; overflow-x: auto; padding: 8px 10px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface); font-family: ui-monospace, 'Cascadia Code', Consolas, monospace; font-size: 12px; white-space: pre; }
  .ph-hubbox { margin-top: 10px; border-radius: 12px; background: var(--surface2); padding: 14px 16px; }
  .ph-hubtoken { display: block; overflow-x: auto; font-family: ui-monospace, 'Cascadia Code', Consolas, monospace; font-size: 12px; white-space: pre; }
  .ph-hubacts { display: flex; gap: 8px; margin-top: 10px; }
</style>

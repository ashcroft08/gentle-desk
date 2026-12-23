<script lang="ts">
  // The Phone section (phone-access T1b, S2, S3, S7, S8), from the approved
  // artboard `design/phone-access/01-settings.html`. Its four states are the
  // artboard's, and the slice decides between them - never a guess:
  //
  // A  off: the switch alone, and the line that says no port is opened.
  // B  on, not published yet: where it listens, the Tailscale status line, the
  //    numbered steps (the serve line and the phone's address, each copyable).
  // B2 on and already published (L7): "Publicado en tu red", the address, and the
  //    steps folded under "Ver cómo se configuró".
  // C  on without Tailscale: the warning line, what to do, and "Volver a comprobar".
  //
  // Nothing here composes an address: the serve line, the phone's address and the
  // loopback addresses are `PhoneView`'s own, derived by the shell from the server
  // it started. This pane dispatches intents and draws what comes back on the live
  // push, so the switch on screen is the switch the app HOLDS - a start that fails
  // arrives as `notice`, never as an optimistic state.
  //
  // The two copyable lines are drawn by ONE shared button (`CopyFeedbackButton`):
  // the exact string the shell derived reaches the clipboard unchanged, and the
  // button itself says whether it got there - the page's own clipboard call is the
  // one that answers, while the CopyText intent only logs a refusal.
  import { dispatchIntent, openLink } from '../bridge'
  import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'
  import CopyFeedbackButton from '../copy-feedback/CopyFeedbackButton.svelte'
  import { language } from '../i18n/language.svelte'
  import { forwardableHref } from '../thread/links'
  import { GUIDE_URL, REVOKE_COMMAND, phoneCopy } from './phone-copy'
  import PhoneHubAgentCard from './PhoneHubAgentCard.svelte'
  import PhoneHubMachinesCard from './PhoneHubMachinesCard.svelte'
  import PhonePushCard from './PhonePushCard.svelte'

  let { phone }: { phone: PhoneView } = $props()

  /** The pane's own words in the language the app holds (0.2.0, D4). */
  const copy = $derived(phoneCopy(language.current))

  /** What the address row shows: only the phone's https address, never a guess. */
  const address = $derived(phone.address)

  /** Whether the steps are drawn open: not published yet, or nothing is running. */
  const steps = $derived(phone.on && !phone.published)

  /** One switch, one intent: the value the app holds is the value to invert. */
  function toggle(): void {
    void dispatchIntent({ type: 'SetPhoneAccess', data: { on: !phone.on } })
  }

  function recheck(): void {
    void dispatchIntent({ type: 'RecheckPhoneAccess' })
  }

  function rotate(): void {
    void dispatchIntent({ type: 'RotatePhonePrefix' })
  }

  /** Web Push's switch and its two actions (web-push T5). */
  function togglePush(): void {
    void dispatchIntent({ type: 'SetPhonePush', data: { on: !phone.push } })
  }

  function removeDevice(device: PhoneView['push_devices'][number]): void {
    void dispatchIntent({
      type: 'RemovePhonePushDevice',
      data: { label: device.label, created_at: device.created_at },
    })
  }

  function testPush(): void {
    void dispatchIntent({ type: 'TestPhonePush' })
  }

  /** The guide opens in the system browser, like every other link of the app. */
  function guide(event: MouseEvent): void {
    event.preventDefault()
    const href = forwardableHref(GUIDE_URL)
    if (href !== null) void openLink(href)
  }
</script>

<div class="ph-card">
  <div class="ph-row">
    <div class="ph-grow">
      <b>{copy.switchLabel}</b>
      <div class="ph-sub">
        {phone.on
          ? copy.listening(phone.listening.join(', '))
          : copy.offSub}
      </div>
    </div>
    <button
      class="ph-sw"
      type="button"
      role="switch"
      id="settings-control-phone-switch"
      aria-checked={phone.on}
      aria-label={copy.switchLabel}
      onclick={toggle}></button>
  </div>

  {#if phone.on && phone.notice !== null}
    <!-- The switch is on and nothing listens: the start's own reason, never a
         crash and never a silent port. -->
    <p class="ph-note" role="status">{copy.startFailed(phone.notice)}</p>
  {/if}

  {#if phone.on && phone.tailnet.type === 'Ready'}
    <p class="ph-status">
      <span class="ph-dot ok" aria-hidden="true"></span>
      {copy.ready(phone.tailnet.data.machine)}
    </p>
  {:else if phone.on && phone.tailnet.type === 'Unavailable'}
    <p class="ph-status">
      <span class="ph-dot warn" aria-hidden="true" title={phone.tailnet.data.reason}></span>
      {copy.unavailable}
    </p>
    <p class="ph-note">{copy.unavailableNote}</p>
    <div class="ph-acts">
      <button class="btn" type="button" onclick={recheck}>{copy.recheck}</button>
    </div>
  {/if}

  {#if phone.on && phone.published}
    <p class="ph-pub"><span aria-hidden="true">✓</span> {copy.published}</p>
  {/if}

  {#if phone.on && phone.published && address !== null}
    <div class="ph-cmd">
      <code class="ph-url">{address}</code>
      <CopyFeedbackButton text={address} label={copy.copy} />
    </div>
  {/if}

  {#if phone.on && steps && phone.tailnet.type === 'Ready'}
    {#if phone.command !== null}
      <div class="ph-steps">
        <div class="ph-step">
          <div>
            <p><b>{copy.stepPublish}</b> {copy.stepPublishHint}</p>
            <div class="ph-cmd">
              <code>{phone.command}</code>
              <CopyFeedbackButton text={phone.command} label={copy.copy} />
            </div>
          </div>
        </div>
        {#if address !== null}
          <div class="ph-step">
            <div>
              <p><b>{copy.stepOpen}</b> {copy.stepOpenHint}</p>
              <div class="ph-cmd">
                <code class="ph-url">{address}</code>
                <CopyFeedbackButton text={address} label={copy.copy} />
              </div>
            </div>
          </div>
        {/if}
      </div>
    {/if}
  {:else if phone.on && phone.published}
    <details class="ph-how">
      <summary>{copy.howSummary}</summary>
      <p>{copy.howBody(phone.command ?? '')}</p>
    </details>
  {/if}

  {#if phone.on && phone.running}
    <div class="ph-acts">
      <button class="btn" type="button" id="settings-control-phone-rotate" onclick={rotate}>{copy.rotate}</button>
    </div>
  {/if}
</div>

{#if phone.on}
  <PhonePushCard
    {phone}
    {copy}
    onToggle={togglePush}
    onRemoveDevice={removeDevice}
    onTest={testPush} />
{/if}

<PhoneHubAgentCard {phone} />
<PhoneHubMachinesCard {phone} />

<p class="ph-limits">
  {copy.limits}
  {#if phone.published}{copy.rotateWarns}{/if}
  {copy.revoke} <code>{REVOKE_COMMAND}</code>.
  <a href={GUIDE_URL} onclick={guide}>{copy.guide}</a>
</p>

<style>
  /* The card is the unchecked-artboard's shape in the house's own tokens
     (`design/system.md`): one surface, one border, the settings' radius. */
  .ph-card { border-radius: 12px; background: var(--surface2); padding: 14px 16px; }
  .ph-row { display: flex; align-items: center; gap: 12px; }
  .ph-grow { flex: 1; }
  .ph-sub { margin-top: 2px; color: var(--faint); font-size: 12px; }
  /* The switch: the artboard's 36x20 track with its 16px knob. */
  .ph-sw { flex: none; position: relative; width: 36px; height: 20px; padding: 0; border: 0; border-radius: 999px; background: var(--border); cursor: pointer; }
  .ph-sw::after { content: ''; position: absolute; top: 2px; left: 2px; width: 16px; height: 16px; border-radius: 50%; background: var(--muted); transition: transform 120ms ease; }
  .ph-sw[aria-checked='true'] { background: var(--accent); }
  .ph-sw[aria-checked='true']::after { transform: translateX(16px); background: var(--bg); }
  /* The status line and the published line: a dashed rule above, a dot, a word. */
  .ph-status, .ph-pub { display: flex; align-items: center; gap: 8px; margin-top: 12px; padding-top: 10px; border-top: 1px dashed var(--border); font-size: 12.5px; }
  .ph-pub { border-top: 0; padding-top: 0; margin-top: 10px; color: var(--success); }
  .ph-dot { width: 8px; height: 8px; border-radius: 50%; }
  .ph-dot.ok { background: var(--success); }
  .ph-dot.warn { background: var(--warning); }
  .ph-note { margin: 8px 0 0; color: var(--muted); font-size: 12.5px; line-height: 1.5; }
  /* The numbered steps: the artboard's counter in the accent's tint. */
  .ph-steps { display: flex; flex-direction: column; gap: 10px; margin-top: 14px; counter-reset: ph; }
  .ph-step { display: grid; grid-template-columns: 22px 1fr; gap: 8px; }
  .ph-step::before { counter-increment: ph; content: counter(ph); display: grid; place-items: center; width: 20px; height: 20px; border-radius: 50%; background: var(--tint); color: var(--accent); font-size: 11px; font-weight: 700; }
  .ph-step > div { min-width: 0; }
  .ph-step p { margin: 0; color: var(--muted); font-size: 12.5px; line-height: 1.5; }
  .ph-step p b { color: var(--text); }
  /* One copyable line: the code, and the button that hands it to the clipboard. */
  .ph-cmd { display: flex; align-items: center; gap: 8px; margin-top: 6px; padding: 6px 6px 6px 10px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface); }
  .ph-cmd code { flex: 1; min-width: 0; overflow: hidden; font-family: ui-monospace, 'Cascadia Code', Consolas, monospace; font-size: 12px; text-overflow: ellipsis; white-space: nowrap; }
  .ph-url { color: var(--accent); }
  .ph-acts { display: flex; gap: 8px; margin-top: 12px; }
  /* The folded setup (L7): the artboard's disclosure, one accent link. */
  .ph-how { margin-top: 12px; }
  .ph-how summary { color: var(--accent); font-size: 12.5px; cursor: pointer; }
  .ph-how p { margin: 6px 0 0; color: var(--muted); font-size: 12px; line-height: 1.6; }
  .ph-limits { margin-top: 14px; color: var(--faint); font-size: 12px; line-height: 1.6; }
</style>

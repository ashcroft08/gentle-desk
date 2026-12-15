<script lang="ts">
  // The Phone section's notification card (web-push T5, artboards A/B/C):
  // the toggle, the three moments, the S3 preconditions, the subscribed devices
  // and the test button. It draws only while phone access is on, the condition
  // the pane keeps around it.
  import type { PhoneView_Serialize as PhoneView } from '../contract/bindings'
  import { ago } from '../home/ago'
  import { language } from '../i18n/language.svelte'
  import type { PhoneCopy } from './phone-copy'

  let {
    phone,
    copy,
    onToggle,
    onRemoveDevice,
    onTest,
  }: {
    phone: PhoneView
    copy: PhoneCopy
    onToggle: () => void
    onRemoveDevice: (device: PhoneView['push_devices'][number]) => void
    onTest: () => void
  } = $props()

  /** The created-at phrase: today's clock, or the day and clock of an older one. */
  function whenText(ms: number): string {
    const date = new Date(ms)
    const now = new Date()
    const tag = language.current === 'es' ? 'es' : 'en'
    const clock = new Intl.DateTimeFormat(tag, {
      hour: '2-digit',
      minute: '2-digit',
      hour12: false,
    }).format(date)
    if (date.toDateString() === now.toDateString()) {
      return language.current === 'es' ? `hoy a las ${clock}` : `today at ${clock}`
    }
    const day = new Intl.DateTimeFormat(tag, { day: 'numeric', month: 'short' }).format(date)
    return `${day} ${clock}`
  }

  type LastResult = NonNullable<PhoneView['push_devices'][number]['last_result']>

  /** The last send attempt's own line: outcome and when it happened. */
  function resultLine(result: LastResult): string {
    const age = ago(language.current, Date.now(), result.at_ms ?? 0)
    if (result.outcome === 'ok') return copy.lastResultOk(age)
    if (result.outcome === 'throttled') return copy.lastResultFailed('HTTP 429', age)
    if (result.outcome === 'gone' || result.outcome === 'refused') {
      return copy.lastResultFailed(`HTTP ${result.status ?? '?'}`, age)
    }
    const reason =
      result.network === 'timeout'
        ? copy.networkTimeout
        : result.network === 'connect'
          ? copy.networkConnect
          : copy.networkOther
    return copy.lastResultFailed(reason, age)
  }

  function deviceLine(device: PhoneView['push_devices'][number]): string {
    const when =
      device.created_at === null ? null : copy.subscribedAt(whenText(device.created_at))
    const last =
      device.last_result !== null
        ? resultLine(device.last_result)
        : device.last_push_at === null
          ? copy.noPushYet
          : copy.lastPush(ago(language.current, Date.now(), device.last_push_at))
    return when === null ? last : `${when} \u00b7 ${last}`
  }
</script>

<section class="ph-push" aria-label={copy.pushTitle}>
  <h4 class="ph-h">{copy.pushTitle}</h4>
  <p class="ph-hint">{copy.pushHint}</p>
  <div class="ph-card">
    <div class="ph-row">
      <div class="ph-grow">
        <b>{copy.pushSwitchLabel}</b>
        <div class="ph-sub">{phone.push ? copy.pushOnSub : copy.pushOffSub}</div>
      </div>
      <button
        class="ph-sw"
        type="button"
        role="switch"
        aria-checked={phone.push}
        aria-label={copy.pushSwitchLabel}
        onclick={onToggle}></button>
    </div>

    {#if phone.push}
      <ul class="ph-moments" aria-label={copy.pushMomentsLabel}>
        <li>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--warning)" stroke-width="2.4" aria-hidden="true"><circle cx="12" cy="12" r="9" /><path d="M12 7v6M12 16.5v.5" /></svg>
          <span><b>{copy.momentNeedsTitle}</b> — {copy.momentNeedsHint}</span>
        </li>
        <li>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="2.4" aria-hidden="true"><circle cx="12" cy="12" r="9" /><path d="M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .8-1 1.5M12 16.5v.5" /></svg>
          <span><b>{copy.momentQuestionTitle}</b> — {copy.momentQuestionHint}</span>
        </li>
        <li>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--success)" stroke-width="2.4" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
          <span><b>{copy.momentDoneTitle}</b> — {copy.momentDoneHint}</span>
        </li>
      </ul>

      <div class="ph-needs">
        <p class="ph-k">{copy.preconditionsLabel}</p>
        <ul>
          <li><span class="ph-dot ok" aria-hidden="true"></span><span><b>{copy.preconditionAppTitle}</b> {copy.preconditionAppHint}</span></li>
          <li><span class="ph-dot ok" aria-hidden="true"></span><span><b>{copy.preconditionPwaTitle}</b> {copy.preconditionPwaHint}</span></li>
        </ul>
      </div>

      <div class="ph-devs" aria-label={copy.pushDevicesLabel}>
        {#each phone.push_devices as device (device.label + ' ' + device.created_at)}
          <div class="ph-dev">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="var(--muted)" stroke-width="1.8" aria-hidden="true"><rect x="7" y="2.5" width="10" height="19" rx="2.5" /><path d="M11 18.5h2" /></svg>
            <div class="ph-grow">
              <span class="ph-nm">{device.label}</span>
              <div class="ph-sub">{deviceLine(device)}</div>
            </div>
            <button class="btn" type="button" onclick={() => onRemoveDevice(device)}>{copy.removeDevice}</button>
          </div>
        {/each}
      </div>

      <div class="ph-acts">
        <button class="btn" type="button" onclick={onTest}>{copy.sendTest}</button>
      </div>
    {/if}
  </div>
  {#if phone.push}
    <p class="ph-sec"><b>{copy.pushSecurityLabel}</b> {copy.pushSecurityBody}</p>
  {/if}
</section>

<style>
  /* The notification card (web-push T5, artboards A/B/C). */
  .ph-push { margin-top: 18px; }
  .ph-card { border: 1px solid var(--border); border-radius: 12px; background: var(--surface2); padding: 12px 14px; }
  .ph-row { display: flex; align-items: center; gap: 12px; }
  .ph-grow { flex: 1; }
  .ph-sub { margin-top: 2px; color: var(--faint); font-size: 12px; }
  /* The switch: the artboard's 36x20 track with its 16px knob. */
  .ph-sw { flex: none; position: relative; width: 36px; height: 20px; padding: 0; border: 0; border-radius: 999px; background: var(--border); cursor: pointer; }
  .ph-sw::after { content: ''; position: absolute; top: 2px; left: 2px; width: 16px; height: 16px; border-radius: 50%; background: var(--muted); transition: transform 120ms ease; }
  .ph-sw[aria-checked='true'] { background: var(--accent); }
  .ph-sw[aria-checked='true']::after { transform: translateX(16px); background: var(--bg); }
  .ph-dot { width: 8px; height: 8px; border-radius: 50%; }
  .ph-dot.ok { background: var(--success); }
  .ph-acts { display: flex; gap: 8px; margin-top: 12px; }
  .ph-h { margin: 0; font-size: 13px; font-weight: 600; }
  .ph-hint { margin: 4px 0 10px; color: var(--muted); font-size: 12px; line-height: 1.5; }
  .ph-moments { list-style: none; margin: 12px 0 0; padding: 10px 0 0; border-top: 1px dashed var(--border); display: grid; gap: 7px; }
  .ph-moments li { display: grid; grid-template-columns: 18px 1fr; gap: 8px; color: var(--muted); font-size: 12.5px; line-height: 1.45; }
  .ph-moments li b { color: var(--text); font-weight: 600; }
  .ph-moments svg { margin-top: 2px; }
  .ph-needs { margin-top: 12px; padding-top: 10px; border-top: 1px dashed var(--border); }
  .ph-k { margin: 0; font-size: 11.5px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; color: var(--faint); }
  .ph-needs ul { list-style: none; margin: 8px 0 0; padding: 0; display: grid; gap: 6px; }
  .ph-needs li { display: flex; gap: 8px; align-items: baseline; color: var(--muted); font-size: 12.5px; line-height: 1.45; }
  .ph-needs li .ph-dot { transform: translateY(-1px); }
  .ph-needs li b { color: var(--text); font-weight: 600; }
  .ph-devs { margin-top: 12px; padding-top: 10px; border-top: 1px dashed var(--border); }
  .ph-dev { display: flex; align-items: center; gap: 10px; padding: 8px 0; border-bottom: 1px solid color-mix(in srgb, var(--border) 60%, transparent); }
  .ph-dev:last-child { border-bottom: none; }
  .ph-nm { font-weight: 600; }
  .ph-sec { margin-top: 12px; color: var(--faint); font-size: 12px; line-height: 1.6; }
  .ph-sec b { color: var(--muted); font-weight: 600; }
</style>

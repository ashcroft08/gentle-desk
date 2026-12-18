<script lang="ts">
  // The Usage pane (Límites de uso): the subscription usage the shell's own
  // sources report. It draws the slice the read answered, and reads nothing when
  // it appears: the run of the sources happens on the view's open, off the
  // window's thread, once. "Check again" asks for another load, and `refreshing`
  // is what makes that ask visible while it is on its way: the same quiet reading
  // line the first read draws, never a frozen block.
  //
  // One rounded card per provider on a slightly lighter dark surface, separated
  // by a gap. Card header: provider name bold left; right is a red pill badge
  // when a limit is reached, otherwise the muted plan/account name. Under it one
  // row per window: label left, rounded gauge (accent normally, danger when the
  // limit is reached/100%), and the right-aligned "X% · countdown" line whose
  // percentage turns danger when reached. The word always carries a reached
  // limit, never colour alone.
  //
  // A provider that answered "no data" says so and draws no gauge at all (it is
  // filtered out of the drawn cards, as the shell's own panel does), a provider
  // with no window says that in its own sentence, and a provider that failed
  // keeps its own reason.
  //
  // A package that is not installed is ONE line and one button: the install runs
  // in a terminal window the user reads, never silently from here.
  import { openTerminal } from '../bridge'
  import type { UsageView_Serialize as UsageView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { paneOf, windowCount } from './usage'
  import { countdownText, usageCopy, windowLabel } from './usage-copy'

  let {
    usage,
    refreshing = false,
    onRefresh = () => {},
  }: {
    /** The usage as the view's read answered, or null before any read. */
    usage: UsageView | null
    /** Whether a load the user asked for is in flight: the reading line. */
    refreshing?: boolean
    /** Asks the shell for one more load: the pane's only read path. */
    onRefresh?: () => void
  } = $props()

  /** The pane's own words in the language the app holds (0.2.0, D4). */
  const copy = $derived(usageCopy(language.current))

  /** What the terminal said when it could not open, or `null`. */
  let terminalError = $state<string | null>(null)

  const pane = $derived(paneOf(usage))

  async function install(): Promise<void> {
    terminalError = await openTerminal('InstallUsageSources')
  }
</script>

{#if pane.kind === 'reading' || refreshing}
  <!-- The quiet waiting line: the one read runs on the shell's own thread. -->
  <p class="quiet" role="status">{copy.reading}</p>
{:else if pane.kind === 'missing'}
  <p class="quiet">{copy.missing}</p>
  <p class="why">{copy.missingWhy}</p>
  <div class="acts">
    <button class="btn accent" type="button" onclick={() => void install()}>{copy.install}</button>
    <button class="btn" type="button" onclick={onRefresh}>{copy.checkAgain}</button>
  </div>
  <p class="note">{copy.installNote}</p>
{:else if pane.kind === 'unreadable' || pane.kind === 'failed'}
  <!-- Something the read needed could not be used: say why, in the shell's own
       words, and offer the same safe retry. -->
  <p class="quiet" role="status">{copy.cannotRead(pane.reason)}</p>
  <div class="acts">
    <button class="btn" type="button" onclick={onRefresh}>{copy.checkAgain}</button>
  </div>
  <p class="note">{copy.retrySafe}</p>
{:else}
  {#if pane.providers.length === 0}
    <p class="quiet">{copy.noProviders}</p>
  {:else}
    <!-- One rounded card per provider, the pane's whole column wide: the PANE
         scrolls, so nothing here has a scroll of its own and no provider is
         ever sliced. -->
    <div class="ucards">
      {#each pane.providers as provider, index (provider.provider)}
        {@const head = `usage-provider-${index}`}
        <section class="ucard" aria-labelledby={head}>
          <div class="ucard-head">
            <h4 class="uname" id={head}>{provider.provider}</h4>
            {#if provider.reached}
              <span class="ubadge">{copy.limitReached}</span>
            {:else if provider.plan !== null}
              <span class="uplan">{copy.plan(provider.plan)}</span>
            {/if}
          </div>

          {#if provider.status === 'NoData'}
            <!-- No credentials, nothing fetched: no gauge, and no zero either. -->
            <p class="quiet">{copy.noData}</p>
            <p class="note">{copy.noDataWhy}</p>
          {:else if provider.status === 'Failed'}
            <p class="quiet" role="status">
              {copy.providerFailed}{provider.error === null ? '' : `: ${provider.error}`}
            </p>
          {:else if windowCount(provider) === 0}
            <!-- D3: a provider of its own that answered with no window says so,
                 and never borrows the line about the whole read. -->
            <p class="quiet">{copy.noWindows}</p>
          {:else}
            <div class="uwindows">
              {#each provider.limits as limit (limit.name)}
                {#each limit.windows as window (`${limit.name}-${window.label}`)}
                  {@const reset = countdownText(copy, window.resets)}
                  <div class="uwindow">
                    <span class="ulabel">{windowLabel(copy, window.label)}</span>
                    <span class="ubar" class:danger={window.reached} aria-hidden="true">
                      <i style="width: {window.width}"></i>
                    </span>
                    <span class="ushare"><span class="upercent" class:reached={window.reached}>{window.percent}%</span>{#if reset !== null}<span class="ureset">{` · ${reset}`}</span>{/if}</span>
                  </div>
                {/each}
              {/each}
            </div>
          {/if}
        </section>
      {/each}
    </div>
  {/if}

  <div class="acts">
    <button class="btn" type="button" onclick={onRefresh}>{copy.checkAgain}</button>
  </div>
  <p class="note">{copy.note}</p>
{/if}

{#if terminalError !== null}
  <p class="quiet" role="status">{terminalError}</p>
{/if}

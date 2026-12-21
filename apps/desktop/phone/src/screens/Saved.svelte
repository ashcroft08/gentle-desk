<script lang="ts">
  // One stored session, READ-ONLY, and the dormant composer that resumes it
  // (phone-sessions S2, S4; phone-chat-states T1/S4; pwa-parity S4).
  //
  // The screen says what it is before it says anything else: a quiet preview strip
  // with the eye icon and «Vista rápida · Últimos turnos», then the newest page of
  // the thread in the very rows the open chat draws (`screens/Row.svelte`), then
  // nothing else - a long session is read in PARTS on the phone: while older
  // messages exist (`thread.more`) the strip carries «Cargar anteriores», which
  // asks the page older than the rows the screen already holds and prepends it
  // (`reads.loadEarlier`); «Cargar todo» stays as the way to open the whole chat
  // on the computer. No desktop dead end for reading.
  //
  // Three states are said instead of guessed, because a silent empty thread would
  // read as "this session said nothing":
  //
  // - `Unreadable` (this run could not read the file) draws the centered card of
  //   the artboard (chat_sesion_grande_8_mib.html, T2/S5) with one primary pill
  //   action «Cargar chat completo» that opens the full chat on the computer, no
  //   strip and no partial rows - and the composer stays enabled, because a
  //   session can be resumed without being read;
  // - the session that left the computer's store is the 404 of its route: the
  //   screen says so and offers the one way out, back to the history.
  import { onDestroy } from 'svelte'
  import type {
    LanguageView,
    PhoneSavedThreadView_Serialize as SavedThread,
  } from '../../../src/phone/contract'
  import { perform, type Act } from '../act'
  import ResumeDock from '../composer/ResumeDock.svelte'
  import { createResumeFlow } from '../composer/resumeFlow.svelte'
  import type { PhoneCopy } from '../copy'
  import { retain } from '../markdown'
  import type { Resumed } from '../resume'
  import Row from './Row.svelte'

  let {
    session,
    thread,
    gone = false,
    loadingEarlier = false,
    onEarlier = () => {},
    copy,
    language,
    act = perform,
    onBack,
    onDone,
  }: {
    /** The opaque id the address carries: what `continue` and `before` pages name. */
    session: string
    /** The transcript page(s), `null` until the read answers. */
    thread: SavedThread | null
    /** The route answered 404: that session is no longer on this computer. */
    gone?: boolean
    /** An older page is on the wire (pwa-parity S4). */
    loadingEarlier?: boolean
    /** Asks the page older than the rows on screen (pwa-parity S4). */
    onEarlier?: () => void
    copy: PhoneCopy
    language: LanguageView
    act?: Act
    /** One level up: the history. */
    onBack: () => void
    /** The resume landed: the shell goes to the chat it answered. */
    onDone: (done: Resumed) => void
  } = $props()

  /** The card's pill and the dock share one flow: resuming the session on the
   *  computer (`continue`), the one way out an unreadable file has. */
  const flow = createResumeFlow({
    session: () => session,
    act: (request) => act(request),
    onDone: (done) => onDone(done),
  })
  onDestroy(() => flow.dispose())

  /** The ids of the rows on screen, so the markdown cache keeps only those. */
  const ids = $derived((thread?.items ?? []).map((item) => item.data.id))

  $effect(() => {
    retain(ids)
  })

  /** Whether the file could be read at all: the one state that says why not. */
  const unreadable = $derived(thread !== null && thread.state !== 'Ready')
</script>

<div class="pwa-scroll">
  {#if gone}
    <div class="pwa-plain">
      <h2>{copy.savedGone}</h2>
      <p>{copy.savedGoneBody}</p>
    </div>
  {:else if thread === null}
    <p class="pwa-vh" role="status">{copy.loadingHistory}</p>
    <div class="pwa-thread">
      {#each [0, 1, 2] as line (line)}
        <div class="pwa-skrow" aria-hidden="true">
          <span class="pwa-skbody">
            <span class="pwa-sk pwa-t" style="width: {62 - line * 8}%"></span>
            <span class="pwa-sk pwa-m" style="width: {44 - line * 6}%"></span>
          </span>
        </div>
      {/each}
    </div>
  {:else if unreadable}
    <div class="pwa-limit">
      <section class="pwa-limit-card">
        <span class="pwa-limit-ic" aria-hidden="true">
          <svg viewBox="0 0 24 24">
            <path d="M4 8.5h16V19a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V8.5z" />
            <path d="M3 4.5h18v4H3z" />
            <path d="M10 12.5h4" />
          </svg>
        </span>
        <h2>{copy.savedNoPreviewTitle}</h2>
        <p>{copy.savedUnreadableBody}</p>
        <button
          class="pwa-limit-act"
          type="button"
          disabled={flow.busy !== null || flow.failure !== null}
          onclick={() => void flow.openOnly()}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M20 11a8 8 0 1 0-2.3 6.3M20 4v7h-7" />
          </svg>
          <span>{flow.busy === 'open' ? copy.savedCard.opening : copy.savedCard.open}</span>
        </button>
      </section>
    </div>
  {:else}
    <div class="pwa-quick">
      <div class="pwa-quick-label">
        <svg width="15" height="15" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6S2 12 2 12z" />
          <circle cx="12" cy="12" r="2.4" />
        </svg>
        <span>{copy.savedStrip.label}</span>
      </div>
      {#if thread.more}
        <button
          class="pwa-quick-load"
          type="button"
          disabled={loadingEarlier}
          onclick={() => onEarlier()}
        >
          <svg width="15" height="15" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M20 11a8 8 0 1 0-2.3 6.3M20 4v7h-7" />
          </svg>
          <span>{loadingEarlier ? copy.savedStrip.loadingEarlier : copy.savedStrip.earlier}</span>
        </button>
      {/if}
      <button
        class="pwa-quick-load"
        type="button"
        disabled={flow.busy !== null || flow.failure !== null}
        onclick={() => void flow.openOnly()}
      >
        <svg width="15" height="15" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M4 12h16M14 6l6 6-6 6" />
        </svg>
        <span>{flow.busy === 'open' ? copy.savedStrip.loadingAll : copy.savedStrip.loadAll}</span>
      </button>
    </div>
    <div class="pwa-thread">
      {#each thread.items as item (item.data.id)}
        <Row {item} />
      {/each}
    </div>
  {/if}
</div>

{#if gone}
  <div class="pwa-dock">
    <button class="pwa-act pwa-ghost" type="button" onclick={onBack}>{copy.backToHistory}</button>
  </div>
{:else if thread !== null}
  <ResumeDock {flow} {language} hint={unreadable ? copy.savedCard.hint : undefined} />
{:else}
  <!-- Nothing to resume yet: the transcript's read is what says whether this id
       still names a session. The dock arrives with the answer, so the screen keeps
       its shape (an empty docking strip) instead of jumping when it does. -->
  <div class="pwa-dock"></div>
{/if}

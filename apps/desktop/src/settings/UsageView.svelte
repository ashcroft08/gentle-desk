<script lang="ts">
  // The header's Usage view (header-usage S1; usage-fast T1, S1): the usage pane
  // moved out of Settings so the quota is one click away beside Perfil. It owns
  // its own read of the DEDICATED `usage_snapshot` command - cached in the
  // bridge and warmed at app start - started only while the view is active, so
  // it never waits behind the Settings panes and never runs while the chat is
  // the view. The modal header's refresh (and the retry in states that offer it)
  // asks for a forced fresh read.
  import UsagePane from './UsagePane.svelte'
  import { usageSnapshot } from '../bridge'
  import type { UsageView_Serialize as UsageView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { chatCopy } from '../chat/copy'

  let {
    active = false,
    heading = true,
  }: {
    /** Whether this view is on screen: a read happens only while it is. */
    active?: boolean
    /** Whether it draws its own heading: a modal title already names it (T1). */
    heading?: boolean
  } = $props()

  const copy = $derived(chatCopy(language.current))

  /** The last usage answer this view holds, kept across a failed refresh. */
  let usage = $state<UsageView | null>(null)
  /** Whether a read is on its way right now. */
  let busy = $state(false)
  /** The read generation: a canceled or superseded read's answer is ignored. */
  let generation = 0

  /** The header's refresh action: ask for a fresh read (read(true)). */
  export function refresh(): void {
    void read(true)
  }

  async function read(force: boolean): Promise<void> {
    const mine = ++generation
    busy = true
    try {
      const answered = await usageSnapshot(force)
      if (mine === generation && answered !== null) usage = answered
    } catch {
      // Keep the previous reading; the pane stays usable and busy stops below.
    } finally {
      if (mine === generation) busy = false
    }
  }

  $effect(() => {
    if (!active) return
    void read(false)
    return () => {
      // Stop listening to the read this open started: no answer lands after the
      // view is gone, and nothing starts while it is inactive.
      generation += 1
      busy = false
    }
  })
</script>

<div class="settings-pane usage-view">
  <div class="pane-body">
    {#if heading}<h3>{copy.usageToggle}</h3>{/if}
    <UsagePane
      usage={usage}
      refreshing={busy && usage !== null}
      onRefresh={() => void read(true)}
    />
  </div>
</div>

<style>
  /* The pane's dialog padding gives its left edge to the rail; in the main view
     there is no rail, so the content gets the ordinary view margin instead. */
  .usage-view {
    padding: 16px 24px 24px;
  }
</style>

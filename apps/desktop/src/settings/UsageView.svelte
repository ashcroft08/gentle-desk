<script lang="ts">
  // The header's Usage view (header-usage S1): the usage pane moved out of
  // Settings so the quota is one click away beside Perfil. It owns its own one
  // read of `settings_snapshot`, started only while the view is active, so the
  // sources run when the view opens and never while the chat is the view.
  import UsagePane from './UsagePane.svelte'
  import { createSettingsRead } from './snapshot.svelte'
  import { language } from '../i18n/language.svelte'
  import { chatCopy } from '../chat/copy'

  let {
    active = false,
  }: {
    /** Whether this view is on screen: a read happens only while it is. */
    active?: boolean
  } = $props()

  const copy = $derived(chatCopy(language.current))

  /** The view's own one read, the same command Settings used. */
  const read = createSettingsRead()

  $effect(() => {
    if (!active) return
    return read.start()
  })
</script>

<div class="settings-pane usage-view">
  <div class="pane-body">
    <h3>{copy.usageToggle}</h3>
    <UsagePane
      usage={read.snapshot?.usage ?? null}
      refreshing={read.busy && read.snapshot !== null}
      onRefresh={() => read.again()}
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

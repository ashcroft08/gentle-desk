<script lang="ts">
  // The tab's first band (profile-management T6a, artboard section 1): which
  // profile THIS chat runs, said once. The label names the scope, the name is the
  // profile, and the one tag left is "predeterminado" - drawn only for a chat that
  // is NOT bound, where it says something different: this chat follows the shared
  // default, it did not choose (L18).
  //
  // The approximation of L25 is NOT a line any more: it is the name's own tooltip,
  // reachable by keyboard, so the fact stays and the paragraph goes. Nothing here
  // is an action - the unbind left the tab (L21) and choosing a profile happens on
  // that profile's card - so the band draws no button at all.
  import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
  import type { ProfileCopy } from './copy'
  import ProfileTip from './ProfileTip.svelte'
  import { usedName } from './rules'

  let { view, copy }: { view: ChatProfile; copy: ProfileCopy } = $props()

  /** The profile this chat runs, or `null` when the store names none. */
  const name = $derived(usedName(view))

  /** Whether this chat bound a profile of its own, which is the tag's own rule. */
  const bound = $derived(view.bound !== null)
</script>

<section class="pvband" aria-label={copy.kicker}>
  <p class="pvlabel">{copy.kicker}</p>
  {#if name !== null}
    <h2 class="pvname">
      <ProfileTip text={copy.approximation}>{name}</ProfileTip>
      {#if !bound}<span class="pvtagon">{copy.tagDefault}</span>{/if}
    </h2>
  {/if}
</section>

<style>
  /* The artboard's `.band`: one scope, said once, separated from the profiles. */
  .pvband {
    padding-bottom: 14px;
    margin-bottom: 14px;
    border-bottom: 1px solid var(--border);
  }

  .pvlabel {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  /* The artboard's `.btitle`: the name, with its tooltip, and the one tag. */
  .pvname {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 3px 0 0;
    font-size: 18px;
    font-weight: 600;
  }

  .pvtagon {
    display: inline-block;
    padding: 2px 8px;
    border: 1px solid currentColor;
    border-radius: 999px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
  }
</style>

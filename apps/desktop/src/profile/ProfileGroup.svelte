<script lang="ts">
  // One card of the Profile tab (profile-management T6a, the artboard's `.pcard`):
  // the head that opens it - the profile's name, the quiet "predeterminado" mark of
  // the profile the global layer uses (T6b, the artboard's own line), the quiet "in
  // this chat" mark of the card this chat runs (L18), its summary and the chevron -
  // and the body it controls. The whole head is one button, so a card is one tab
  // stop and Enter or Space opens it; the `...` menu is a SIBLING of that button,
  // because a button cannot hold another one.
  //
  // The pin group is the same card with an explanation of its own, which is why
  // `tip` wraps the head in the shared tooltip: the sentence that says a pin
  // belongs to the workspace stays, as a description instead of a paragraph (L26).
  import type { Snippet } from 'svelte'
  import Icon from '../icons/Icon.svelte'
  import ProfileTip from './ProfileTip.svelte'

  let {
    title,
    summary = '',
    tag = '',
    defaultTag = '',
    tip = '',
    expanded,
    panelId,
    onToggle,
    menu,
    children,
  }: {
    /** The card's own name: a profile's name, or the pin group's word. */
    title: string
    /** The quiet line at the right edge: what the card holds, in a word. */
    summary?: string
    /** A quiet mark beside the name: "in this chat" on the card in use. */
    tag?: string
    /** The other quiet mark: "predeterminado", on the profile gentle-pi uses. */
    defaultTag?: string
    /** The head's explanation, when it has one; empty for a profile card. */
    tip?: string
    /** Whether its body is drawn. */
    expanded: boolean
    /** The id of the body, so the head can point at it with `aria-controls`. */
    panelId: string
    /** Opens this card, or closes it when it is the open one. */
    onToggle: () => void
    /** The card's own actions, drawn beside its name (profile-management T3). */
    menu?: Snippet
    /** The card's body. */
    children: Snippet
  } = $props()
</script>

{#snippet head()}
  <button
    class="pvhead"
    type="button"
    aria-expanded={expanded}
    aria-controls={panelId}
    onclick={onToggle}
  >
    <span class="pvtitle">{title}</span>
    {#if defaultTag !== ''}
      <span class="pvdefmark">{defaultTag}</span>
    {/if}
    {#if tag !== ''}
      <span class="pvmark">{tag}</span>
    {/if}
    {#if summary !== ''}
      <span class="pvsum">{summary}</span>
    {/if}
    <span class="pvchev" class:open={expanded} aria-hidden="true">
      <Icon name="chevronDown" size={12} />
    </span>
  </button>
{/snippet}

<div class="pvcard">
  <h3 class="pvrow">
    {#if tip !== ''}
      <ProfileTip text={tip} cls="pvrowwrap">{@render head()}</ProfileTip>
    {:else}
      {@render head()}
    {/if}
    {#if menu}
      <div class="pvacts">
        {@render menu()}
      </div>
    {/if}
  </h3>
  <div class="pvbody" id={panelId} hidden={!expanded}>
    {@render children()}
  </div>
</div>

<style>
  /* The artboard's `.pcard`. No `overflow: hidden`: a cell's picker opens BELOW
     its row and must not be cut by the card's bottom edge (L10); the head carries
     the card's inner radius itself, so its hover fill follows the corners. */
  .pvcard {
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface);
  }

  .pvrow {
    display: flex;
    align-items: center;
    gap: 2px;
    margin: 0;
    padding-right: 6px;
    font-size: inherit;
    font-weight: inherit;
  }

  /* The head takes what the actions leave, so the two never overlap. */
  :global(.pvrowwrap) {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
  }

  .pvacts {
    display: flex;
    flex: none;
    align-items: center;
  }

  .pvhead {
    display: flex;
    flex: 1 1 auto;
    min-width: 0;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border: 0;
    border-radius: 11px;
    background: transparent;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }

  .pvhead:hover {
    background: var(--surface2);
  }

  .pvhead[aria-expanded='true'] {
    border-radius: 11px 11px 0 0;
  }

  .pvtitle {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The quiet mark of the profile this chat runs (L18): its WORD is the state. */
  .pvmark {
    flex: none;
    padding: 1px 7px;
    border: 1px solid currentColor;
    border-radius: 999px;
    color: var(--accent);
    font-size: 10.5px;
    font-weight: 600;
    white-space: nowrap;
  }

  /* The artboard's other tag (line 328): "predeterminado", quieter than the one
     that says this chat's own profile, because it is about every other chat. */
  .pvdefmark {
    flex: none;
    padding: 1px 7px;
    border: 1px solid currentColor;
    border-radius: 999px;
    color: var(--muted);
    font-size: 10.5px;
    font-weight: 600;
    white-space: nowrap;
  }

  .pvsum {
    margin-left: auto;
    overflow: hidden;
    color: var(--faint);
    font-size: 11.5px;
    font-weight: 400;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pvchev {
    display: inline-flex;
    flex: none;
    color: var(--muted);
    transition: transform 120ms ease;
  }

  .pvchev.open {
    transform: rotate(180deg);
  }

  .pvbody {
    padding: 4px 12px 12px;
    border-top: 1px solid var(--border);
  }

  @media (prefers-reduced-motion: reduce) {
    .pvchev {
      transition: none;
    }
  }
</style>

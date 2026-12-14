<script lang="ts" module>
  // One id per tooltip drawn, so `aria-describedby` names a node no other one claims.
  let next = 0
</script>

<script lang="ts">
  // ONE explanation, on the control it explains (profile-management T6a, L26):
  // the maintainer's rule is that no explanation is printed - each control carries
  // its own short bubble and, because the bubble is also the control's accessible
  // DESCRIPTION, a screen reader gets the same words. It opens on hover AND on
  // keyboard focus, never on hover alone.
  //
  // It is ONE component for the whole tab, so the layer cannot drift apart: it
  // wraps the control (a button, a menu item, or a heading that is focusable only
  // for this) and, on mount, binds the bubble to the FIRST interactive element it
  // finds - or to its own wrapper when it holds none. The wrapper is a plain span
  // by default; `tag` lets a section title keep being its own heading.
  //
  // Its class names are its own (`ptip`, `ptipwrap`), never one of app.css's, and
  // every value is a theme.css token: surface, border, shadow, 12 px, radius 8.
  //
  // The bubble is `aria-hidden`: it lives INSIDE the control it describes, so
  // leaving it exposed would fold its sentences into that control's accessible
  // NAME. A node referenced by `aria-describedby` is used as the description even
  // when it is hidden, which is exactly the behaviour a tooltip description wants.
  import type { Snippet } from 'svelte'
  import { passesEdge, scrollRight } from './edges'

  let {
    text,
    tag = 'span',
    cls = '',
    children,
  }: {
    /** What the control explains, in one or two short sentences. */
    text: string
    /** The wrapper's element: `h4` and `h2` keep their heading semantics. */
    tag?: string
    /** A consumer's own class, for layout (the wrapper is the child's root). */
    cls?: string
    /** The control the bubble belongs to. */
    children: Snippet
  } = $props()

  /** The wrapper, so this component can bind the bubble to what it holds. */
  let host = $state<HTMLElement>()

  /** The bubble, so opening it can measure it against the window. */
  let bubble = $state<HTMLElement>()

  /** The bubble's id, unique for this instance and referenced by the control. */
  const id = `profile-tip-${next++}`

  /** Whether the bubble is drawn open: hover or focus, nothing else. */
  let open = $state(false)

  /** Whether the bubble opens from the control's RIGHT edge: the window's edge. */
  let end = $state(false)

  /**
   * The bubble's place, in ONE rule, measured when it OPENS (never every frame:
   * the panel moves only through the user's own actions, and a bubble that is
   * closed is re-measured the next time it opens).
   *
   * The wrapper is the positioning box and the bubble is anchored to its LEFT
   * edge (`left: 0` in `.ptip.on`), so the bubble fits while `wrap.left + bubble`
   * stays inside the COLUMN the tooltip is drawn in - the profile's own body,
   * measured by `scrollRight`, whose 320 px the status panel takes off the window.
   * When that sum passes it - the `...` glyph at the right of a card, the menu
   * behind it, the foot's last button - the bubble takes `.end` and hangs from the
   * wrapper's RIGHT edge instead (`left: auto; right: 0`). Nothing more: a bubble
   * wider than the column cannot be fixed by moving it, and one that hangs past
   * the column's START edge only reaches back over the card, where no scroller
   * below it can grow a bar.
   */
  function place(): void {
    const wrap = host
    const tip = bubble
    if (wrap === undefined || tip === undefined) return
    const left = wrap.getBoundingClientRect().left
    end = passesEdge(left, tip.getBoundingClientRect().width, scrollRight(wrap))
  }

  $effect(() => {
    const node = host
    if (node === undefined) return
    const inner = node.querySelector<HTMLElement>(
      'button, a[href], input, select, textarea, [role="menuitem"]',
    )
    const control = inner ?? node
    // A heading that explains something is reachable by keyboard only because of
    // this: it holds no control of its own to take the focus.
    if (inner === null) control.setAttribute('tabindex', '0')
    control.setAttribute('aria-describedby', id)
    const show = () => {
      open = true
      place()
    }
    const hide = () => (open = false)
    control.addEventListener('mouseenter', show)
    control.addEventListener('mouseleave', hide)
    control.addEventListener('focus', show)
    control.addEventListener('blur', hide)
    return () => {
      control.removeEventListener('mouseenter', show)
      control.removeEventListener('mouseleave', hide)
      control.removeEventListener('focus', show)
      control.removeEventListener('blur', hide)
    }
  })
</script>

<svelte:element this={tag} class="ptipwrap {cls}" bind:this={host}>
  {@render children()}
  <span
    class="ptip"
    class:end
    class:on={open}
    id={id}
    role="tooltip"
    aria-hidden="true"
    bind:this={bubble}>{text}</span
  >
</svelte:element>

<style>
  /* The wrapper is a positioning box only: the control keeps its own layout.
     Its display travels through a property of its own name: a consumer that needs
     the wrapper to be something else (the `...` menu's items, which stack) sets
     `--ptip-display` on the wrapper's class instead of fighting this rule's
     scoped specificity. Nothing sets it here, so nothing changes. */
  .ptipwrap {
    position: relative;
    display: var(--ptip-display, inline-flex);
    align-items: center;
  }

  /* The house's bubble: surface, border, shadow, 12 px, radius 8, and never a
     click target of its own. Its width is its TEXT's (`max-content`), never the
     wrapper's: an absolutely positioned box with only a `max-width` shrinks to
     the containing block - a 24 px glyph - and breaks the sentence word by word.
     The cap keeps a long note a paragraph, not a band across the window.

     CLOSED, it hangs from the control's RIGHT edge (`left: auto; right: 0`). It is
     closed only by `visibility`, so its box is still laid out and still counted by
     the profile's scroller: at the control's LEFT edge a 320 px box reached past
     the card and the Profile view drew a horizontal scrollbar with nothing visible
     to scroll to (the maintainer's report), and the status panel's own column only
     took more room away. Hanging right, an invisible box reaches back over the
     card, where no scroller below it grows a bar. `.ptip.on` puts it back. */
  .ptip {
    position: absolute;
    z-index: 36;
    top: calc(100% + 6px);
    left: auto;
    right: 0;
    width: max-content;
    max-width: 320px;
    padding: 7px 9px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
    box-shadow: var(--shadow);
    color: var(--text);
    font-size: 12px;
    font-weight: 400;
    line-height: 1.45;
    letter-spacing: 0;
    text-align: left;
    text-transform: none;
    white-space: normal;
    pointer-events: none;
    opacity: 0;
    visibility: hidden;
    transition: opacity 90ms ease;
  }

  /* OPEN: the bubble grows from the control's left edge, where a reader expects the
     sentence to start, and only `.end` moves it back. */
  .ptip.on {
    left: 0;
    right: auto;
    opacity: 1;
    visibility: visible;
  }

  /* The control near the column's right edge: `place()` measured that the bubble
     would leave it, so it hangs from the control's right edge instead. It is
     declared AFTER `.ptip.on`: the two selectors weigh the same, so the last one
     wins, and a bubble can never hang left while it is open and never hang right
     while it is closed. */
  .ptip.end {
    left: auto;
    right: 0;
  }

  @media (prefers-reduced-motion: reduce) {
    .ptip {
      transition: none;
    }
  }
</style>

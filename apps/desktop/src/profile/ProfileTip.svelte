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

  /** The bubble's id, unique for this instance and referenced by the control. */
  const id = `profile-tip-${next++}`

  /** Whether the bubble is drawn open: hover or focus, nothing else. */
  let open = $state(false)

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
    const show = () => (open = true)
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
  <span class="ptip" class:on={open} id={id} role="tooltip" aria-hidden="true">{text}</span>
</svelte:element>

<style>
  /* The wrapper is a positioning box only: the control keeps its own layout. */
  .ptipwrap {
    position: relative;
    display: inline-flex;
    align-items: center;
  }

  /* The house's bubble: surface, border, shadow, 12 px, radius 8, and never a
     click target of its own. */
  .ptip {
    position: absolute;
    z-index: 36;
    top: calc(100% + 6px);
    left: 0;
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

  .ptip.on {
    opacity: 1;
    visibility: visible;
  }

  @media (prefers-reduced-motion: reduce) {
    .ptip {
      transition: none;
    }
  }
</style>

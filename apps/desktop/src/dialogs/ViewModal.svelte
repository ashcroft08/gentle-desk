<script lang="ts">
  // The shared modal for a main view (modals-views T1, S2): Uso and Perfil open
  // over the chat instead of replacing it. It reuses the house's bits-ui Dialog
  // (role dialog, aria-modal, focus trapped) with the wide, window-bounded card
  // and its own scrolling body. Escape and the close control close it; while a
  // nested dialog, popover or field above it owns Escape, the modal yields.
  import { Dialog } from 'bits-ui'
  import type { Snippet } from 'svelte'
  import Icon from '../icons/Icon.svelte'

  let {
    open = $bindable(false),
    title,
    titleName,
    titleLarge = false,
    fit = false,
    bare = false,
    profileWide = false,
    diagramWide = false,
    engramWide = false,
    agentsWide = false,
    headerAction,
    closeLabel,
    onClose = () => {},
    children,
  }: {
    /** Whether this modal is open; the shell owns the state. */
    open?: boolean
    /** The dialog's own title. */
    title: string
    /** The title's accessible name when it differs from the visible words. */
    titleName?: string
    /** Whether the title takes the emphasized 20px/700 treatment (Uso, Engram). */
    titleLarge?: boolean
    /** Whether the card sizes to its content instead of the fixed 680px height (Límites de uso). */
    fit?: boolean
    /** Whether the content draws its own header instead of the shared title row (Perfil). */
    bare?: boolean
    /** Whether the card takes the wider Perfil width instead of the shared 760px. */
    profileWide?: boolean
    /** Whether the card takes the diagram viewer's large width and height. */
    diagramWide?: boolean
    /** Whether the card takes the Engram viewer's wide master-detail width. */
    engramWide?: boolean
    /** Whether the card takes the Agents modal's wide two-column width. */
    agentsWide?: boolean
    /** An optional control before the close button in the header. */
    headerAction?: Snippet
    /** The close control's accessible word and tooltip. */
    closeLabel: string
    /** The shell's callback once the dialog has asked to close. */
    onClose?: () => void
    /** The view drawn inside the modal. */
    children: Snippet
  } = $props()

  /**
   * Whether a layer above this modal owns Escape: a nested dialog/alertdialog, an
   * open popover/menu, or a field holding the caret. The outer modal must not
   * close under them.
   */
  function aboveOwnsEscape(): boolean {
    const modal = document.querySelector('.view-modal')
    const active = document.activeElement
    if (
      modal !== null &&
      active instanceof HTMLElement &&
      modal.contains(active) &&
      active.closest(
        'input, textarea, select, [contenteditable="true"], [role="menu"], [role="listbox"], .route-pop',
      ) !== null
    ) {
      return true
    }
    return document.querySelectorAll('[role="dialog"], [role="alertdialog"]').length > 1
  }

  function escape(event: Event): void {
    if (aboveOwnsEscape()) event.preventDefault()
  }

  /** The primitive's close (Escape, its close control) reaches the shell here. */
  function changed(next: boolean): void {
    if (next) return
    onClose()
  }
</script>

<Dialog.Root bind:open onOpenChange={changed}>
  <Dialog.Portal>
    <Dialog.Overlay class="ovl" />
    <Dialog.Content
      class={`dlg wide view-modal${fit ? ' fit' : ''}${profileWide ? ' profile-wide' : ''}${diagramWide ? ' diagram-wide' : ''}${engramWide ? ' engram-wide' : ''}${agentsWide ? ' agents-wide' : ''}`}
      interactOutsideBehavior="ignore"
      onEscapeKeydown={escape}
      onCloseAutoFocus={(event) => event.preventDefault()}
    >
      {#if bare}
        <Dialog.Title class="vm-sr" aria-label={titleName}>{title}</Dialog.Title>
      {:else}
        <div class={`vm-head${titleLarge ? ' title-large' : ''}`}>
          <Dialog.Title class="dt" aria-label={titleName}>{title}</Dialog.Title>
          {#if headerAction}{@render headerAction()}{/if}
          <Dialog.Close class="ic vm-close" aria-label={closeLabel} title={closeLabel}>
            <Icon name="x" size={16} />
          </Dialog.Close>
        </div>
      {/if}
      <div class="vm-body">
        {@render children()}
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

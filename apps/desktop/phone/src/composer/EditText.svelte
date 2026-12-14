<script lang="ts">
  // The full-screen editor of an editor question (phone-access S6 P2, artboard
  // 03-pwa-actions.html, G2): "Editar" opens the text at the size a phone can
  // write in, with Guardar and Cancelar.
  //
  // Four rules, and each one is the window's own (`dialogs/EditorDialog.svelte`):
  //
  // - the text starts from the extension's prefill and lives here and nowhere
  //   else (S2): it is never pushed while it is being written;
  // - a plain Enter is a newline, because this box is for writing; only the chord
  //   (Ctrl+Enter, Cmd+Enter on a Mac) saves;
  // - the focus opens in the text, which is the whole reason this screen exists;
  // - Cancelar does NOT answer the question: it goes back to the zone that asked,
  //   which is still one tap from the dialog's own Cancel. The text is handed back
  //   so opening the editor again never loses what was written.
  import { onMount, untrack } from 'svelte'
  import type { ComposerCopy } from './copy'

  let {
    title,
    text,
    cancel,
    copy,
    busy = false,
    onSave,
    onBack,
  }: {
    /** The question's own title: the box's name, exactly as the extension wrote it. */
    title: string
    /** The text the box starts with: the prefill, or what was written before. */
    text: string
    /** The dialog's own Cancel word, which the window draws too. */
    cancel: string
    copy: ComposerCopy
    busy?: boolean
    onSave: (text: string) => void
    onBack: (text: string) => void
  } = $props()

  // The text the box STARTS with: a later push never rewrites what is written.
  let typed = $state(untrack(() => text))
  let box = $state<HTMLTextAreaElement | null>(null)

  onMount(() => box?.focus())

  function keyed(event: KeyboardEvent): void {
    if (event.key !== 'Enter' || !(event.ctrlKey || event.metaKey)) return
    event.preventDefault()
    onSave(typed)
  }
</script>

<section class="pwa-full" aria-label={title}>
  <header class="pwa-full-h">
    <h2 class="pwa-full-t">{title}</h2>
  </header>
  <textarea
    class="pwa-full-a"
    aria-label={title}
    spellcheck="false"
    bind:this={box}
    bind:value={typed}
    onkeydown={keyed}
  ></textarea>
  <div class="pwa-row pwa-full-b">
    <button class="pwa-opt" type="button" onclick={() => onBack(typed)}>{cancel}</button>
    <button class="pwa-opt pwa-pri" type="button" disabled={busy} onclick={() => onSave(typed)}>
      {copy.save}
    </button>
  </div>
</section>
